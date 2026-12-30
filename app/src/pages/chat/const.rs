/// Page title for the Agent Chat workspace.
pub const CHAT_PAGE_TITLE: &str = "Agent Workspace";

/// Page subtitle summarizing zero built-ins and progressive disclosure.
pub const CHAT_PAGE_SUBTITLE: &str = "Zero built-in skills or prompts · Mainstream progressive loading · PC <-> Mobile interop · YOLO & Antigravity Swarm";

/// Page eyebrow label.
pub const CHAT_PAGE_EYEBROW: &str = "NATIVE EUV AGENT CLIENT";

/// Page header badge text.
pub const CHAT_PAGE_BADGE: &str = "0 Built-ins";

/// Empty chat state headline (preserved constant).
pub const CHAT_EMPTY_TITLE: &str = "No built-in prompts or skills loaded";

/// Empty chat state guidance description (preserved constant).
pub const CHAT_EMPTY_SUBTITLE: &str = "All modes and actions run via / commands: /yolo, /mode, /model set, /mcp, /skills, /run, /clone, /swarm, /help.";

/// Editorial Welcome Stage headline displayed on an empty thread.
pub const CHAT_WELCOME_HEADLINE: &str = "What shall we build?";

/// Quick-Connect inline model setup card heading when no model profile is active.
pub const CHAT_QC_TITLE: &str = "Quick-Connect AI Model";

/// Quick-Connect inline model setup badge text.
pub const CHAT_QC_BADGE: &str = "Local JSON";

/// Quick-Connect inline model setup guidance subtitle.
pub const CHAT_QC_SUB: &str = "Pick a 1-click provider preset to pre-fill Base URL, Wire API, and env-key template in Models.";

/// Primary button label opening the Custom Models modal from Quick-Connect.
pub const CHAT_BTN_CONFIGURE_MODEL: &str = "Configure Model";

/// Short quick-connect pill label for OpenAI.
pub const CHAT_PRESET_LBL_OPENAI: &str = "OpenAI";

/// Short quick-connect pill label for Codex Responses.
pub const CHAT_PRESET_LBL_CODEX: &str = "Codex";

/// Short quick-connect pill label for Anthropic.
pub const CHAT_PRESET_LBL_ANTHROPIC: &str = "Anthropic";

/// Short quick-connect pill label for Gemini.
pub const CHAT_PRESET_LBL_GEMINI: &str = "Gemini";

/// Short quick-connect pill label for OpenRouter.
pub const CHAT_PRESET_LBL_OPENROUTER: &str = "OpenRouter";

/// Short quick-connect pill label for Ollama Local.
pub const CHAT_PRESET_LBL_OLLAMA: &str = "Ollama";

/// Starter card 1 title for inspecting Git working-tree diff.
pub const CHAT_STARTER_DIFF_TITLE: &str = "Explore Diff";

/// Starter card 1 description for inspecting Git working-tree diff.
pub const CHAT_STARTER_DIFF_DESC: &str = "Inspect working-tree Git changes and spot issues fast";

/// Starter card 2 title for DeepSearch workspace evidence synthesis.
pub const CHAT_STARTER_SEARCH_TITLE: &str = "DeepSearch Workspace";

/// Starter card 2 description for DeepSearch workspace evidence synthesis.
pub const CHAT_STARTER_SEARCH_DESC: &str =
    "Search files across the repository with ranked evidence";

/// Starter card 3 title for Long-Term Memory inspection.
pub const CHAT_STARTER_MEMORY_TITLE: &str = "Long-Term Memory";

/// Starter card 3 description for Long-Term Memory inspection.
pub const CHAT_STARTER_MEMORY_DESC: &str = "Review persistent workspace facts and recalled context";

/// Starter card 4 title for Plugins Center and Dynamic Import.
pub const CHAT_STARTER_PLUGINS_TITLE: &str = "Plugins & Dynamic Import";

/// Starter card 4 description for Plugins Center and Dynamic Import.
pub const CHAT_STARTER_PLUGINS_DESC: &str =
    "Toggle optional plugins or hot-import a plugin.json pack";

/// Slash command dispatched by the Explore Diff starter card.
pub const CHAT_CMD_DIFF: &str = "/diff";

/// Slash command fallback dispatched by the DeepSearch starter card.
pub const CHAT_CMD_DEEPSEARCH: &str = "/deepsearch";

/// Slash command fallback dispatched by the Long-Term Memory starter card.
pub const CHAT_CMD_MEMORY: &str = "/memory";

/// Live streaming message identifier used by the SSE streaming slot.
pub const CHAT_STREAMING_MSG_ID: &str = "streaming-live";

/// Live streaming message timestamp caption.
pub const CHAT_STREAMING_TIMESTAMP: &str = "Live";

/// Log source label recorded when a user copies a chat message to clipboard.
pub const CHAT_LOG_SRC_COPY: &str = "chat";

/// Log entry message recorded when a chat message is copied to clipboard.
pub const CHAT_LOG_COPIED: &str = "Copied message Markdown to clipboard";

/// Source badge label for core slash commands in the `/` autocomplete tray.
pub const CHAT_SLASH_SOURCE_CORE: &str = "Core";

/// Telemetry segment delimiter matching `refresh_composer_telemetry`.
pub const CHAT_TELE_SEP: &str = " · ";

/// Substring identifying token count segments inside composer telemetry.
pub const CHAT_TELE_TOK_MARKER: &str = "tok";

/// Prefix identifying context percentage segments inside composer telemetry.
pub const CHAT_TELE_CTX_MARKER: &str = "ctx";

/// Composer input placeholder hint.
pub const CHAT_COMPOSER_PLACEHOLDER: &str =
    "Message or /command (/yolo, /mode, /model set, /plugins, /memory, /deepsearch, /help)...";

/// Hermes slash-command autocomplete entries: `(trigger, usage_hint, instant_exec)`.
pub const HERMES_SLASH_SUGGESTIONS: [(&str, &str, bool); 25] = [
    (
        "/swarm",
        "/swarm <task|board|status|stop> — run multi-agent Swarm inside Chat",
        false,
    ),
    (
        "/goal",
        "/goal <objective|status|cancel> — autonomous iterative goal loop",
        false,
    ),
    (
        "/loop",
        "/loop <30s|5m|5x> <prompt|status|stop> — recurring prompt loop",
        false,
    ),
    ("/plan", "/plan [task|off] — read-only planning mode", false),
    (
        "/yolo",
        "/yolo [on|off] — toggle YOLO approval bypass",
        true,
    ),
    (
        "/sendmode",
        "/sendmode [queue|interrupt] — queue or interrupt while streaming",
        true,
    ),
    (
        "/mode",
        "/mode [ask|plan|auto|yolo] — switch execution mode",
        false,
    ),
    ("/ask", "/ask — ask before writes & commands", true),
    ("/auto", "/auto — auto-approve safe workspace actions", true),
    (
        "/model",
        "/model set <url> <id> [key] — configure or switch model",
        false,
    ),
    ("/models", "/models — open atomic model form", true),
    (
        "/attach",
        "/attach [path] — attach local image or text file",
        false,
    ),
    (
        "/export",
        "/export [md|json] — export active thread to workspace",
        true,
    ),
    ("/mcp", "/mcp — inspect local MCP servers (read-only)", true),
    (
        "/skills",
        "/skills — inspect local skills & rules (read-only)",
        true,
    ),
    ("/clear", "/clear — clear current conversation", true),
    ("/new", "/new — start a clean thread", true),
    (
        "/status",
        "/status — show model, mode & workspace status",
        true,
    ),
    (
        "/diff",
        "/diff [path] — inspect working-tree Git diff",
        true,
    ),
    ("/run", "/run <cmd> — execute workspace command", false),
    ("/clone", "/clone <url> [dir] — clone Git repository", false),
    (
        "/charter",
        "/charter [status|pin constraint|add milestone|done|reset] — mission charter",
        false,
    ),
    (
        "/coord",
        "/coord [status|goal|focus|decide|reset] — coordination telemetry",
        false,
    ),
    ("/settings", "/settings — open Peer & Theme settings", true),
    ("/help", "/help — list available slash commands", true),
];

/// Section title for live agent conversation and composer.
pub const CHAT_SEC_THREAD_TITLE: &str = "Conversation & Command Stream";

/// Section subtitle for the conversation thread.
pub const CHAT_SEC_THREAD_SUB: &str =
    "Executes mainstream slash commands and renders AI Markdown natively via euv-ui";

/// Section title for dynamically emitted AI UI widgets.
pub const CHAT_SEC_DYNAMIC_TITLE: &str = "Dynamic AI UI Components";

/// Section subtitle for dynamic AI UI cards.
pub const CHAT_SEC_DYNAMIC_SUB: &str =
    "Every AI-emitted ```openui block renders as interactive euv-ui native controls";

/// Quick button label running `/status`.
pub const CHAT_BTN_STATUS: &str = "/status";

/// Quick button label running `/help`.
pub const CHAT_BTN_HELP: &str = "/help";

/// Quick button label running `/skills`.
pub const CHAT_BTN_SKILLS: &str = "/skills";

/// Quick button label running `/swarm status`.
pub const CHAT_BTN_SWARM: &str = "/swarm";

/// Quick button label clearing conversation and dynamic blocks.
pub const CHAT_BTN_CLEAR: &str = "Clear";

/// Empty notice for dynamic UI canvas before any AI blocks are emitted.
pub const CHAT_DYNAMIC_EMPTY_TITLE: &str = "Awaiting Dynamic UI Blocks";

/// Empty description for dynamic UI canvas.
pub const CHAT_DYNAMIC_EMPTY_DESC: &str = "Run /status, /help, /permissions, /diff, or emit an ```openui block to render live native components here.";

/// Idle mic dictation pill label in the chat voice control strip.
pub const CHAT_VOICE_BTN_DICTATE: &str = "Dictate";

/// Active recording status notice in the chat composer toolbar.
pub const CHAT_VOICE_BTN_RECORDING: &str = "Listening… Release to stop";

/// Busy transcribing status notice in the chat composer toolbar.
pub const CHAT_VOICE_BTN_TRANSCRIBING: &str = "Transcribing…";

/// Idle speak-latest tooltip label in the chat voice control strip.
pub const CHAT_VOICE_BTN_SPEAK_LATEST: &str = "Speak Latest";

/// Active stop-speaking tooltip label in the chat voice control strip.
pub const CHAT_VOICE_BTN_STOP_SPEAKING: &str = "Stop Speaking";

/// Accessibility label for the chat voice control strip container.
pub const CHAT_VOICE_A11Y_BAR: &str = "Voice controls";

/// Accessibility label for the mic dictation toggle button.
pub const CHAT_VOICE_A11Y_MIC: &str = "Toggle voice dictation";

/// Accessibility label for the speak-latest / stop-speaking button.
pub const CHAT_VOICE_A11Y_SPEAK: &str = "Speak latest assistant reply or stop playback";

/// Compact 1-word composer pill label when send dispatch mode is `Queue`.
pub const CHAT_DISPATCH_QUEUE_PILL: &str = "Queue";

/// Compact 1-word composer pill label when send dispatch mode is `Interrupt`.
pub const CHAT_DISPATCH_INTERRUPT_PILL: &str = "Interrupt";

/// Accessibility label for the send dispatch mode toggle pill (`Queue` vs `Interrupt`).
pub const CHAT_DISPATCH_A11Y_TOGGLE: &str = "Toggle send dispatch mode between Queue and Interrupt";

/// Accessibility label for the clearable queued-prompts indicator pill.
pub const CHAT_DISPATCH_A11Y_CLEAR_QUEUE: &str = "Clear queued prompts";

/// Accessibility label for the compact send scheduling strip container.
pub const CHAT_DISPATCH_A11Y_BAR: &str = "Send scheduling controls";

/// Compact composer strip pill label launching the custom GPU Real-Time Open-Source Voice Call screen.
pub const CHAT_VOICE_CALL_BTN_LABEL: &str = "Voice Call";

/// Accessibility label for the Voice Call launch button in chat.
pub const CHAT_VOICE_CALL_A11Y_BTN: &str = "Start real-time local open-source Voice Call";

/// Accessibility label for the unified single-row chat composer toolbar.
pub const CHAT_COMPOSER_TOOLBAR_A11Y: &str = "Composer toolbar controls";

/// Visible label for the single consolidated Chat inspector toggle.
pub const CHAT_RUN_DETAILS_LABEL: &str = "Run Details";

/// Accessibility label for expanding or collapsing the consolidated Chat inspector controls.
pub const CHAT_RUN_DETAILS_TOGGLE_A11Y: &str = "Toggle run details inspector";

/// Accessibility label for the expanded six-control Chat inspector strip.
pub const CHAT_RUN_DETAILS_CONTROLS_A11Y: &str = "Run details controls";

/// Separator between concise Run Details summary segments.
pub const CHAT_RUN_DETAILS_SEPARATOR: &str = " · ";

/// Singular call summary suffix used by the Run Details toggle.
pub const CHAT_RUN_DETAILS_CALL_SUFFIX: &str = "call";

/// Plural call summary suffix used by the Run Details toggle.
pub const CHAT_RUN_DETAILS_CALLS_SUFFIX: &str = "calls";

/// Concise active Skills summary used by the Run Details toggle.
pub const CHAT_RUN_DETAILS_SKILLS: &str = "Skills";

/// Concise active MCP summary used by the Run Details toggle.
pub const CHAT_RUN_DETAILS_MCP: &str = "MCP";

/// Concise active Calls summary used by the Run Details toggle.
pub const CHAT_RUN_DETAILS_CALLS: &str = "Calls";

/// Concise active Topology summary used by the Run Details toggle.
pub const CHAT_RUN_DETAILS_TOPOLOGY: &str = "Topology";

/// Concise active Charter summary used by the Run Details toggle.
pub const CHAT_RUN_DETAILS_CHARTER: &str = "Charter";

/// Concise active Snapshots summary used by the Run Details toggle.
pub const CHAT_RUN_DETAILS_SNAPSHOTS: &str = "Snapshots";

/// Visible label for the composer advanced-actions toggle.
pub const CHAT_MORE_LABEL: &str = "More";

/// Accessibility label for expanding or collapsing secondary composer actions.
pub const CHAT_MORE_TOGGLE_A11Y: &str = "Toggle more composer actions";

/// Accessibility label for the expanded secondary composer actions tray.
pub const CHAT_MORE_TRAY_A11Y: &str = "More composer actions";

/// Unified height in logical pixels for every chip in the chat composer toolbar.
pub const CHAT_TOOLBAR_CHIP_HEIGHT_PX: f32 = 28.0;

/// Unified horizontal padding in logical pixels for text+icon chips in the chat composer toolbar.
pub const CHAT_TOOLBAR_CHIP_PAD_X_PX: f32 = 9.0;

/// Compact horizontal padding in logical pixels for chips on narrow mobile viewports.
pub const CHAT_TOOLBAR_CHIP_PAD_X_COMPACT_PX: f32 = 7.5;

/// Unified vector icon edge size in logical pixels for text+icon chips in the chat composer toolbar (`14px`, aligned with `euv`).
pub const CHAT_TOOLBAR_CHIP_ICON_PX: f32 = 14.0;

/// Unified vector icon edge size in logical pixels for 28x28 circular icon-only composer toolbar buttons (`14px`, aligned with `euv`).
pub const CHAT_TOOLBAR_ICON_ONLY_PX: f32 = 14.0;

/// Unified icon-to-label gap in logical pixels inside every chip in the chat composer toolbar.
pub const CHAT_TOOLBAR_CHIP_GAP_PX: f32 = 5.0;

/// Unified label font size in logical pixels for every chip in the chat composer toolbar.
pub const CHAT_TOOLBAR_CHIP_FONT_PX: f32 = 12.0;

/// Horizontal and vertical wrap gap in logical pixels between chips in the chat composer toolbar.
pub const CHAT_TOOLBAR_ROW_GAP_PX: f32 = 6.0;

/// Compact gap in logical pixels between chips on narrow mobile viewports.
pub const CHAT_TOOLBAR_ROW_GAP_COMPACT_PX: f32 = 5.0;

/// Accessibility label for the slim Agent Context & Trace Strip at the top of the chat pane.
pub const CHAT_INSPECTOR_STRIP_A11Y: &str = "Agent context and execution trace strip";

/// Accessibility label for the Skills inventory chip in the Chat Inspector Strip.
pub const CHAT_INSPECTOR_A11Y_SKILLS: &str = "Toggle loaded Skills inspector";

/// Accessibility label for the MCP servers inventory chip in the Chat Inspector Strip.
pub const CHAT_INSPECTOR_A11Y_MCP: &str = "Toggle loaded MCP servers inspector";

/// Accessibility label for the Calls execution trace chip in the Chat Inspector Strip.
pub const CHAT_INSPECTOR_A11Y_CALLS: &str = "Toggle MCP and tool call execution trace";

/// Accessibility label for the collapsible detail drawer panel in the Chat Inspector.
pub const CHAT_INSPECTOR_DRAWER_A11Y: &str = "Agent context inspector drawer";

/// Accessibility label for closing the collapsible Chat Inspector drawer.
pub const CHAT_INSPECTOR_CLOSE_A11Y: &str = "Close context inspector drawer";

/// Drawer title for the Skills inventory view.
pub const CHAT_INSPECTOR_TITLE_SKILLS: &str = "Loaded Skills";

/// Drawer title for the MCP servers inventory view.
pub const CHAT_INSPECTOR_TITLE_MCP: &str = "MCP Servers & Tools";

/// Drawer title for the Execution Trace view.
pub const CHAT_INSPECTOR_TITLE_CALLS: &str = "Execution Trace";

/// Empty-state message when zero external skills are discovered in the workspace.
pub const CHAT_INSPECTOR_EMPTY_SKILLS: &str =
    "No external skills discovered in this workspace (0 built-in skills).";

/// Empty-state message when zero MCP servers are configured or plugin-bridged.
pub const CHAT_INSPECTOR_EMPTY_MCP: &str =
    "No MCP servers configured in workspace or user MCP configs.";

/// Empty-state message when zero execution calls match the current trace filter.
pub const CHAT_INSPECTOR_EMPTY_CALLS: &str =
    "No tool, MCP, client-control, or skill calls recorded in this thread yet.";

/// Status badge text for a skill actively loaded into Tier 1 working context.
pub const CHAT_SKILL_BADGE_ACTIVE: &str = "Active";

/// Status badge text for a skill indexed at Tier 0 metadata-only discovery.
pub const CHAT_SKILL_BADGE_TIER0: &str = "Tier 0";

/// Compact action button label activating a Tier 0 skill into Tier 1 context.
pub const CHAT_SKILL_BTN_LOAD: &str = "Load";

/// Compact action button label unloading a Tier 1 skill back to Tier 0 metadata.
pub const CHAT_SKILL_BTN_UNLOAD: &str = "Unload";

/// Compact action button label opening a read-only preview of a skill file.
pub const CHAT_SKILL_BTN_PREVIEW: &str = "View";

/// Status badge text for an enabled MCP server.
pub const CHAT_MCP_STATUS_ENABLED: &str = "Enabled";

/// Status badge text for a disabled MCP server.
pub const CHAT_MCP_STATUS_DISABLED: &str = "Disabled";

/// Quick filter chip label displaying all execution trace categories.
pub const CHAT_TRACE_FILTER_ALL: &str = "All";

/// Quick filter chip label filtering execution trace to MCP calls.
pub const CHAT_TRACE_FILTER_MCP: &str = "MCP";

/// Quick filter chip label filtering execution trace to workspace, plugin, and client-control tool calls.
pub const CHAT_TRACE_FILTER_TOOLS: &str = "Tools";

/// Quick filter chip label filtering execution trace to skill activations.
pub const CHAT_TRACE_FILTER_SKILLS: &str = "Skills";

/// Section label for the JSON input payload inside an expanded call record card.
pub const CHAT_CALL_INPUT_LABEL: &str = "Input";

/// Section label for the succeeded or pending output payload inside an expanded call record card.
pub const CHAT_CALL_OUTPUT_LABEL: &str = "Result / Output";

/// Section label for the error diagnostic payload inside a failed call record card.
pub const CHAT_CALL_ERROR_LABEL: &str = "Error Output";

/// Placeholder caption shown when an in-flight call has not produced output yet.
pub const CHAT_CALL_OUTPUT_PENDING: &str = "Waiting for execution result…";

/// Compact clipboard copy button label inside expanded call record cards.
pub const CHAT_CALL_BTN_COPY: &str = "Copy";

/// Accessibility label for copying a call record's JSON arguments.
pub const CHAT_CALL_A11Y_COPY_INPUT: &str = "Copy call input JSON";

/// Accessibility label for copying a call record's output or error text.
pub const CHAT_CALL_A11Y_COPY_OUTPUT: &str = "Copy call output text";

/// Latency badge text shown while a call record is still executing.
pub const CHAT_CALL_LATENCY_LIVE: &str = "live";

/// Log message recorded when call payload text is copied from the trace inspector.
pub const CHAT_LOG_COPIED_CALL: &str = "Copied call trace payload to clipboard";

/// Maximum scrollable body height in logical pixels for the expanded Chat Inspector drawer on desktop/tablet.
pub const CHAT_INSPECTOR_MAX_BODY_PX: f32 = 240.0;

/// Maximum scrollable body height in logical pixels for the expanded Chat Inspector drawer on compact mobile viewports.
pub const CHAT_INSPECTOR_MAX_BODY_COMPACT_PX: f32 = 176.0;

/// Compact vertical top padding in logical pixels for the slim Agent Context & Trace Strip.
pub const CHAT_INSPECTOR_STRIP_PAD_TOP_PX: f32 = 4.0;

/// Compact vertical bottom padding in logical pixels for the slim Agent Context & Trace Strip.
pub const CHAT_INSPECTOR_STRIP_PAD_BOTTOM_PX: f32 = 2.0;

/// Compact height in logical pixels for filter and action chips inside the expanded inspector drawer.
pub const CHAT_INSPECTOR_MINI_CHIP_HEIGHT_PX: f32 = 24.0;

/// Default Calls chip label when zero calls have been recorded in the active thread.
pub const CHAT_CALLS_EMPTY_CHIP: &str = "Calls 0";

/// Accessibility label for the Mission Charter & Coordination chip in the Chat Inspector Strip.
pub const CHAT_INSPECTOR_A11Y_CHARTER: &str = "Toggle Mission Charter and coordination inspector";

/// Accessibility label for toggling the session snapshots and rollback inspector.
pub const CHAT_INSPECTOR_A11Y_SNAPSHOTS: &str = "Toggle session snapshots and rollback inspector";

/// Drawer title for the Mission Charter & Coordination view.
pub const CHAT_INSPECTOR_TITLE_CHARTER: &str = "Mission Charter & Coordination";

/// Default Charter chip label when no milestones or saved tokens are recorded yet.
pub const CHAT_CHARTER_CHIP_DEFAULT: &str = "Charter";

/// Empty-state guidance shown inside the Charter drawer before any goal, milestone, or constraint is pinned.
pub const CHAT_CHARTER_EMPTY_HINT: &str = "Auto-captures your mission goal on the first prompt, or run /charter pin constraint <rule> or /charter add milestone <title>.";

/// Section heading for the overarching mission goal inside the Charter drawer.
pub const CHAT_CHARTER_SEC_GOAL: &str = "Mission Goal";

/// Section heading for the active recency focus inside the Charter drawer.
pub const CHAT_CHARTER_SEC_FOCUS: &str = "Active Next Step";

/// Section heading for pinned hard constraints inside the Charter drawer.
pub const CHAT_CHARTER_SEC_CONSTRAINTS: &str = "Hard Constraints";

/// Section heading for settled decisions inside the Charter drawer.
pub const CHAT_CHARTER_SEC_DECISIONS: &str = "Pinned Decisions";

/// Section heading for active territory leases and verified blackboard facts inside the Charter drawer.
pub const CHAT_CHARTER_SEC_BLACKBOARD: &str = "Shared Blackboard (Leases & Facts)";

/// Accessibility label prefix for the circular annular context-window occupancy gauge button.
pub const CHAT_CONTEXT_RING_A11Y: &str = "Context window occupancy";

/// Edge dimension in logical pixels for the GPU annular circular context occupancy ring canvas.
pub const CHAT_CONTEXT_RING_CANVAS_PX: f32 = 18.0;

/// Syntax language tag passed to `EuvCodeBlock` for formatted JSON tool call payloads.
pub const CHAT_CODE_LANG_JSON: &str = "json";

/// Syntax language tag passed to `EuvCodeBlock` for plain-text tool call outputs.
pub const CHAT_CODE_LANG_TEXT: &str = "text";

/// Compact live status badge label rendered inside an active streaming thinking card.
pub const CHAT_REASONING_LIVE_BADGE: &str = "Thinking";

/// Compact header title rendered inside a persisted collapsible thinking process card.
pub const CHAT_REASONING_TITLE: &str = "Thinking process";

/// Unit suffix appended to the character count caption on a collapsible thinking card.
pub const CHAT_REASONING_CHARS_SUFFIX: &str = "chars";

/// Accessibility label for copying a thinking process trace to the clipboard.
pub const CHAT_REASONING_A11Y_COPY: &str = "Copy thinking process text";

/// Log message recorded when a thinking process trace is copied to the clipboard.
pub const CHAT_LOG_COPIED_REASONING: &str = "Copied thinking process to clipboard";

/// Subtle compact status caption shown while streaming before any thinking, tool calls, or reply text arrives.
pub const CHAT_STREAMING_WORKING_LABEL: &str = "Working…";

/// Maximum viewport height in logical pixels for the formatted JSON input `EuvCodeBlock` inside expanded tool call cards.
pub const CHAT_CALL_INPUT_MAX_HEIGHT_PX: f32 = 220.0;

/// Maximum viewport height in logical pixels for the formatted output `EuvCodeBlock` inside expanded tool call cards.
pub const CHAT_CALL_OUTPUT_MAX_HEIGHT_PX: f32 = 260.0;

/// Maximum scrollable body height in logical pixels for expanded thinking process cards.
pub const CHAT_REASONING_MAX_HEIGHT_PX: f32 = 220.0;

/// Maximum logical width in pixels for transient Chat-scoped voice notices on compact (`<= 360px`) viewports.
pub const CHAT_VOICE_NOTICE_MAX_WIDTH_COMPACT_PX: f32 = 220.0;

/// Maximum logical width in pixels for transient Chat-scoped voice notices on desktop and tablet viewports.
pub const CHAT_VOICE_NOTICE_MAX_WIDTH_PX: f32 = 320.0;

/// Single-space separator replacing embedded line breaks in compact single-line voice notices.
pub const CHAT_VOICE_NOTICE_LINE_SEP: &str = " ";

/// Compact badge prefix shown in the Chat inspector strip when the active thread runs remotely on a paired device.
pub const CHAT_REMOTE_PC_BADGE_PREFIX: &str = "Remote Device: ";

/// Accessibility label prefix for the Remote Device execution target badge pill in the Chat inspector strip.
pub const CHAT_REMOTE_PC_A11Y_PREFIX: &str = "Remote device execution target: ";

/// Accessibility label for the live vision preview strip mounted above the composer when camera or screen sharing is active.
pub const CHAT_VISION_STRIP_A11Y: &str = "Live camera and screen share preview";

/// Accessibility label for the 1-click Flip Camera action button inside the live camera preview card.
pub const CHAT_VISION_A11Y_FLIP: &str = "Flip front and back camera";

/// Accessibility label for the 1-click Snap action button inside a live vision preview card.
pub const CHAT_VISION_A11Y_SNAP: &str = "Snap live vision frame to prompt";

/// Accessibility label for the 1-click Stop action button inside a live vision preview card.
pub const CHAT_VISION_A11Y_STOP: &str = "Stop live vision sharing";

/// Safety margin in logical pixels subtracted from viewport height before smart auto-scroll locks to turn start.
pub const CHAT_SMART_SCROLL_FIT_MARGIN_PX: f32 = 24.0;

/// Minimum distance from scroll bottom in logical pixels before the floating Jump to Latest pill activates.
pub const CHAT_UNREAD_PILL_THRESHOLD_PX: f32 = 48.0;

/// Stable root node identifier for the primary Coordinator inside the Agent Call Topology Graph.
pub const CHAT_TOPOLOGY_NODE_COORDINATOR: &str = "coordinator";

/// Guaranteed minimum horizontal gap in logical pixels between adjacent layered DAG topology cards (`>= 24.0px`).
pub const CHAT_TOPOLOGY_H_GAP_PX: f32 = 28.0;

/// Guaranteed minimum vertical gap in logical pixels between layered DAG topology bands (`>= 36.0px`).
pub const CHAT_TOPOLOGY_V_GAP_PX: f32 = 44.0;

/// Uniform logical width in pixels for layered DAG topology node cards ensuring deterministic non-overlapping bounds.
pub const CHAT_TOPOLOGY_CARD_W_PX: f32 = 136.0;

/// Default number of most-recent historical messages rendered eagerly before showing the windowed load-earlier button.
pub const CHAT_MESSAGE_WINDOW_INITIAL: usize = 30;

/// Number of additional older messages revealed per click on the windowed load-earlier control.
pub const CHAT_MESSAGE_WINDOW_STEP: usize = 30;

/// Visible button prefix for loading earlier historical messages in a long conversation thread.
pub const CHAT_LOAD_EARLIER_LABEL: &str = "Load earlier messages";

/// Accessibility label for the button revealing earlier historical messages in a windowed thread.
pub const CHAT_LOAD_EARLIER_A11Y: &str = "Load earlier messages in this conversation";

/// Compact mobile button dimension in logical pixels for primary composer and chat controls (`30px`).
pub const CHAT_TOOLBAR_TOUCH_TARGET_MOBILE_PX: f32 = 30.0;

/// Vector icon edge size in logical pixels inside mobile 30px circular composer action buttons (`15px`).
pub const CHAT_TOOLBAR_ICON_MOBILE_PX: f32 = 15.0;

/// Minimum context occupancy percentage (`> 50%`) required before displaying the compact context ring pill in the composer.
pub const CHAT_CONTEXT_VISIBLE_THRESHOLD_PCT: u8 = 50;

/// Accessibility label for the `+` media and attachment popover menu above the chat composer.
pub const CHAT_PLUS_MENU_A11Y: &str = "Add attachment or media menu";

/// Accessibility label for the floating slash-command suggestions popover.
pub const CHAT_SLASH_SUGGESTIONS_A11Y: &str = "Slash command suggestions";

/// Visible label for the Attach File action inside the `+` composer popover menu.
pub const CHAT_PLUS_ACTION_ATTACH: &str = "Attach File";

/// Accessibility label for the Attach File action inside the `+` composer popover menu.
pub const CHAT_PLUS_ACTION_ATTACH_A11Y: &str = "Attach file or image to prompt";

/// Visible button label on assistant message bubbles for starting text-to-speech playback.
pub const CHAT_MSG_READ_ALOUD_LABEL: &str = "Read Aloud";

/// Visible button label on assistant message bubbles while text-to-speech playback is active.
pub const CHAT_MSG_STOP_READING_LABEL: &str = "Stop";

/// Accessibility label for the per-message assistant Read Aloud action button.
pub const CHAT_MSG_READ_ALOUD_A11Y: &str = "Read assistant message aloud";

/// Accessibility label for stopping active per-message assistant Read Aloud playback.
pub const CHAT_MSG_STOP_READING_A11Y: &str = "Stop reading assistant message aloud";

/// Visible button label on assistant message bubbles for regenerating the response.
pub const CHAT_MSG_REGEN_LABEL: &str = "Regenerate";

/// Accessibility label for the per-message assistant Regenerate action button.
pub const CHAT_MSG_REGEN_A11Y: &str = "Regenerate assistant response";

/// Accessibility label for dismissing the transient voice or TTS status/error notice banner.
pub const CHAT_VOICE_NOTICE_DISMISS_A11Y: &str = "Dismiss voice status notice";

/// Angular tessellation segment count for smooth annular ring progress arc sweeps.
pub(crate) const CHAT_CONTEXT_RING_SEGMENTS: usize = 36;

/// Context occupancy percentage threshold transitioning the ring fill to warning color.
pub(crate) const CHAT_CONTEXT_RING_WARN_PCT: u8 = 70;

/// Context occupancy percentage threshold transitioning the ring fill to destructive color.
pub(crate) const CHAT_CONTEXT_RING_CRIT_PCT: u8 = 88;

/// Maximum logical width in pixels for the `Remote PC: <pc_name>` pill in the Chat inspector strip.
pub(crate) const CHAT_REMOTE_PC_PILL_MAX_W_PX: f32 = 220.0;

/// Subtle primary tint alpha used as resting fill for the `Remote PC: <pc_name>` strip pill.
pub(crate) const CHAT_REMOTE_PC_PILL_BG_ALPHA: u8 = 32;

/// Slightly elevated primary tint alpha used on hover for the `Remote PC: <pc_name>` strip pill.
pub(crate) const CHAT_REMOTE_PC_PILL_HOVER_ALPHA: u8 = 48;

/// Prefix key identifying per-segment live streaming reasoning collapse toggles.
pub(crate) const CHAT_TIMELINE_LIVE_REASONING_PREFIX: &str = "live:r:";

/// Desktop thumbnail width in logical pixels for live vision preview cards.
pub(crate) const CHAT_VISION_THUMB_W_PX: f32 = 56.0;

/// Desktop thumbnail height in logical pixels for live vision preview cards.
pub(crate) const CHAT_VISION_THUMB_H_PX: f32 = 34.0;

/// Additional vertical top spacer offset in logical pixels reserved when the sticky Chat mode banner (Swarm/Goal/Loop/Plan) is pinned at the top of the reading lane.
pub(crate) const CHAT_MODE_STICKY_SPACER_PX: f32 = 50.0;

/// Compact mobile thumbnail width in logical pixels for live vision preview cards.
pub(crate) const CHAT_VISION_THUMB_W_COMPACT_PX: f32 = 52.0;

/// Compact mobile thumbnail height in logical pixels for live vision preview cards.
pub(crate) const CHAT_VISION_THUMB_H_COMPACT_PX: f32 = 32.0;

/// Corner radius in logical pixels applied to live vision `SharedImage` thumbnails.
pub(crate) const CHAT_VISION_THUMB_RADIUS_PX: f32 = 6.0;

/// Compact action chip height in logical pixels inside live vision preview cards.
pub(crate) const CHAT_VISION_ACTION_H_PX: f32 = 28.0;

/// Live indicator dot diameter in logical pixels inside live vision preview cards.
pub(crate) const CHAT_VISION_DOT_PX: f32 = 8.0;

/// Placeholder icon size in logical pixels shown inside thumbnail frame before first capture completes.
pub(crate) const CHAT_VISION_PLACEHOLDER_ICON_PX: f32 = 16.0;

/// Live streaming group prefix for grouped consecutive tool-call burst drawers.
pub(crate) const CHAT_LIVE_BURST_PREFIX: &str = "live";

/// Template placeholder token replaced with the total call count in burst summary strings.
pub(crate) const CHAT_TPL_TOTAL: &str = "{total}";

/// Template placeholder token replaced with the formatted duration in burst and topology strings.
pub(crate) const CHAT_TPL_DURATION: &str = "{duration}";

/// Template placeholder token replaced with the failed call count in burst and topology strings.
pub(crate) const CHAT_TPL_FAILED: &str = "{failed}";

/// Template placeholder token replaced with the call count in topology node detail strings.
pub(crate) const CHAT_TPL_COUNT: &str = "{count}";

/// Template placeholder token replaced with the node count in topology summary strings.
pub(crate) const CHAT_TPL_NODES: &str = "{nodes}";

/// Template placeholder token replaced with the edge count in topology summary strings.
pub(crate) const CHAT_TPL_EDGES: &str = "{edges}";

/// Node ID prefix for Layer 1 asynchronous sub-agent nodes.
pub(crate) const CHAT_TOPOLOGY_PREFIX_SUBAGENT: &str = "subagent:";

/// Node ID prefix for Layer 1 paired Remote PC execution target nodes.
pub(crate) const CHAT_TOPOLOGY_PREFIX_REMOTE: &str = "remote:";

/// Node ID prefix for Layer 1 scheduled job nodes.
pub(crate) const CHAT_TOPOLOGY_PREFIX_SCHEDULE: &str = "sched:";

/// Node ID prefix for Layer 2 active Skill nodes.
pub(crate) const CHAT_TOPOLOGY_PREFIX_SKILL: &str = "skill:";

/// Default role badge for Layer 1 A2A remote peer nodes.
pub(crate) const CHAT_TOPOLOGY_ROLE_A2A: &str = "A2A";

/// Topology node identifier prefix for Swarm workers.
pub(crate) const CHAT_TOPOLOGY_PREFIX_SWARM: &str = "swarm:";

/// Topology node identifier prefix for remote A2A peers.
pub(crate) const CHAT_TOPOLOGY_PREFIX_A2A: &str = "a2a:";

/// Topology node identifier prefix for MCP servers.
pub(crate) const CHAT_TOPOLOGY_PREFIX_MCP: &str = "mcp:";

/// Topology node identifier prefix for dynamic plugins.
pub(crate) const CHAT_TOPOLOGY_PREFIX_PLUGIN: &str = "plugin:";

/// Topology node identifier for the Swarm shared board fallback node.
pub(crate) const CHAT_TOPOLOGY_NODE_SWARM_BOARD: &str = "swarm:board";

/// Topology node identifier for an unspecified remote A2A peer call.
pub(crate) const CHAT_TOPOLOGY_NODE_A2A_REMOTE: &str = "a2a:remote";

/// Topology node identifier for the progressive Skills domain.
pub(crate) const CHAT_TOPOLOGY_DOMAIN_SKILLS: &str = "domain:skills";

/// Topology node identifier for the Filesystem & Git tool domain.
pub(crate) const CHAT_TOPOLOGY_DOMAIN_FS: &str = "domain:fs";

/// Topology node identifier for the Shell & Terminal tool domain.
pub(crate) const CHAT_TOPOLOGY_DOMAIN_SHELL: &str = "domain:shell";

/// Topology node identifier for the Vision & Camera tool domain.
pub(crate) const CHAT_TOPOLOGY_DOMAIN_VISION: &str = "domain:vision";

/// Topology node identifier for the Web & HTTP tool domain.
pub(crate) const CHAT_TOPOLOGY_DOMAIN_WEB: &str = "domain:web";

/// Topology node identifier for the Dynamic UI rendering domain.
pub(crate) const CHAT_TOPOLOGY_DOMAIN_UI: &str = "domain:ui";

/// Topology node identifier for the Voice & Audio tool domain.
pub(crate) const CHAT_TOPOLOGY_DOMAIN_VOICE: &str = "domain:voice";

/// Topology node identifier for the Host Client Control tool domain.
pub(crate) const CHAT_TOPOLOGY_DOMAIN_CLIENT: &str = "domain:client";

/// Topology node identifier for general workspace tools.
pub(crate) const CHAT_TOPOLOGY_DOMAIN_TOOLS: &str = "domain:tools";

/// Display label for an unnamed MCP server node.
pub(crate) const CHAT_TOPOLOGY_LABEL_MCP_DEFAULT: &str = "MCP Server";

/// Source label identifying built-in workspace tools.
pub(crate) const CHAT_TOPOLOGY_SRC_BUILTIN: &str = "builtin";

/// Source label identifying workspace tools.
pub(crate) const CHAT_TOPOLOGY_SRC_WORKSPACE: &str = "workspace";

/// Source label identifying A2A peer invocations.
pub(crate) const CHAT_TOPOLOGY_SRC_A2A: &str = "a2a";

/// Source label identifying Swarm invocations.
pub(crate) const CHAT_TOPOLOGY_SRC_SWARM: &str = "swarm";

/// Prefix identifying A2A tool names.
pub(crate) const CHAT_TOPOLOGY_TOOL_PREFIX_A2A: &str = "a2a_";

/// Prefix identifying Swarm tool names.
pub(crate) const CHAT_TOPOLOGY_TOOL_PREFIX_SWARM: &str = "swarm_";

/// Prefix identifying subagent delegation tool names.
pub(crate) const CHAT_TOPOLOGY_TOOL_PREFIX_SUBAGENT: &str = "subagent";

/// Tool name keywords mapped to the Filesystem topology domain.
pub(crate) const CHAT_TOPOLOGY_KW_FS: [&str; 9] = [
    "file",
    "dir",
    "grep",
    "glob",
    "patch",
    "git_",
    "search_files",
    "fs_",
    "diff",
];

/// Tool name keywords mapped to the Shell topology domain.
pub(crate) const CHAT_TOPOLOGY_KW_SHELL: [&str; 6] =
    ["command", "shell", "exec", "terminal", "bash", "process"];

/// Tool name keywords mapped to the Vision topology domain.
pub(crate) const CHAT_TOPOLOGY_KW_VISION: [&str; 6] = [
    "vision",
    "camera",
    "screen",
    "image",
    "capture",
    "screenshot",
];

/// Tool name keywords mapped to the Web topology domain.
pub(crate) const CHAT_TOPOLOGY_KW_WEB: [&str; 6] =
    ["web", "http", "fetch", "browse", "url", "curl"];

/// Tool name keywords mapped to the Dynamic UI topology domain.
pub(crate) const CHAT_TOPOLOGY_KW_UI: [&str; 4] = ["render_euv_ui", "dynamic_ui", "canvas", "ui_"];

/// Tool name keywords mapped to the Voice topology domain.
pub(crate) const CHAT_TOPOLOGY_KW_VOICE: [&str; 6] =
    ["voice", "audio", "tts", "stt", "speak", "mic"];

/// Broadcast mention token matched inside Swarm board posts.
pub(crate) const CHAT_TOPOLOGY_MENTION_ALL: &str = "@all";

/// Coordinator mention token matched inside Swarm board posts.
pub(crate) const CHAT_TOPOLOGY_MENTION_COORDINATOR: &str = "@coordinator";

/// Desktop logical height in pixels for the live GPU-vector Agent Call Topology canvas.
pub(crate) const CHAT_TOPOLOGY_CANVAS_H_PX: f32 = 216.0;

/// Compact mobile logical height in pixels for the live GPU-vector Agent Call Topology canvas.
pub(crate) const CHAT_TOPOLOGY_CANVAS_H_COMPACT_PX: f32 = 176.0;

/// Maximum logical width in pixels for a painted topology node card on desktop/mobile canvases.
pub(crate) const CHAT_TOPOLOGY_NODE_MAX_W_PX: f32 = 148.0;

/// Minimum logical width in pixels for a painted topology node card.
pub(crate) const CHAT_TOPOLOGY_NODE_MIN_W_PX: f32 = 76.0;

/// Fixed logical height in pixels for a painted topology node card.
pub(crate) const CHAT_TOPOLOGY_NODE_H_PX: f32 = 38.0;

/// Horizontal padding in logical pixels inside the topology canvas frame.
pub(crate) const CHAT_TOPOLOGY_CANVAS_PAD_X_PX: f32 = 12.0;

/// Vertical padding in logical pixels inside the topology canvas frame.
pub(crate) const CHAT_TOPOLOGY_CANVAS_PAD_Y_PX: f32 = 10.0;

/// Maximum character count preserved in a selected topology node output preview snippet.
pub(crate) const CHAT_TOPOLOGY_PREVIEW_MAX_CHARS: usize = 160;

/// Overlay stack registration name of the fullscreen Agent Call Topology viewer.
pub(crate) const CHAT_TOPOLOGY_FULLSCREEN_OVERLAY_NAME: &str = "TopologyFullscreenModal";

/// Compact top padding in logical pixels for the floating bottom chat composer dock (`5.0px`).
pub(crate) const CHAT_COMPOSER_DOCK_PAD_TOP_PX: f32 = 5.0;

/// Bottom padding in logical pixels between the composer card and the open software keyboard (`12.0px`).
pub(crate) const CHAT_COMPOSER_DOCK_PAD_BOTTOM_KB_PX: f32 = 12.0;

/// Bottom padding in logical pixels for the floating bottom chat composer dock on compact idle mobile (`5.0px`).
pub(crate) const CHAT_COMPOSER_DOCK_PAD_BOTTOM_IDLE_MOBILE_PX: f32 = 5.0;

/// Accessibility label for the opaque bottom chat composer dock wrapping toolbar, input card, and bottom safe area.
#[cfg(test)]
pub(crate) const CHAT_COMPOSER_DOCK_A11Y: &str = "Chat composer dock";

/// Vertical breathing gap added beneath the floating top header bar in the chat reading lane (`8px`).
pub(crate) const CHAT_TOP_CHROME_GAP_PX: f32 = 8.0;

/// Minimum bottom safe-scroll clearance in logical pixels reserving room for the floating composer dock.
pub(crate) const CHAT_SYMMETRIC_CHROME_MIN_PAD_PX: f32 = 122.0;

/// Accessibility label for the full-height invariant chat message scroll viewport.
#[cfg(test)]
pub(crate) const CHAT_STREAM_SCROLL_A11Y: &str = "Chat conversation scroll viewport";

/// Accessibility label for the top safe-scroll spacer inside the chat stream.
#[cfg(test)]
pub(crate) const CHAT_TOP_SPACER_A11Y: &str = "Chat top safe scroll zone";

/// Accessibility label for the bottom safe-scroll spacer inside the chat stream.
#[cfg(test)]
pub(crate) const CHAT_BOTTOM_SPACER_A11Y: &str = "Chat bottom safe scroll zone";

/// Accessibility label for the detached floating top inspector popover container.
#[cfg(test)]
pub(crate) const CHAT_DETACHED_POPOVER_A11Y: &str = "Chat detached inspector popover";

/// Template placeholder replaced with the completed step count in the Chat cold-start recovery banner.
pub(crate) const CHAT_RECOVERY_TPL_STEPS: &str = "{steps}";

/// Structural fingerprint marker for the streaming working placeholder.
pub(crate) const CHAT_STREAM_STRUCT_WORKING: &str = "W";

/// Structural fingerprint prefix for a streaming Markdown text segment.
pub(crate) const CHAT_STREAM_STRUCT_TEXT: &str = "T";

/// Structural fingerprint prefix for a streaming reasoning segment.
pub(crate) const CHAT_STREAM_STRUCT_REASONING: &str = "R";

/// Structural fingerprint prefix for a streaming tool-call segment.
pub(crate) const CHAT_STREAM_STRUCT_CALL: &str = "C";

/// Structural fingerprint prefix for a streaming dynamic UI block segment.
pub(crate) const CHAT_STREAM_STRUCT_BLOCK: &str = "D";

/// Structural fingerprint prefix for legacy flat streaming fallback segments.
pub(crate) const CHAT_STREAM_STRUCT_FLAT: &str = "F";

/// Logical height in pixels for the per-message Read Aloud action pill on desktop viewports.
pub(crate) const CHAT_MSG_ACTION_HEIGHT_DESKTOP_PX: f32 = 26.0;

/// Logical height in pixels for the per-message Read Aloud action pill on compact mobile viewports (`28px`).
pub(crate) const CHAT_MSG_ACTION_HEIGHT_MOBILE_PX: f32 = 28.0;

/// Horizontal message inset in logical pixels (`0.0` so chat bubbles, code blocks, and actions span the full available message area width without side indentation).
pub(crate) const CHAT_MSG_AVATAR_GUTTER_PX: f32 = 0.0;

/// Viewport width threshold in logical pixels below which chat bubbles tighten inner padding.
pub(crate) const CHAT_MSG_ULTRA_NARROW_VIEWPORT_PX: f32 = 360.0;

/// Vertical gap in logical pixels separating the avatar/author header row, aligned message bubble, and action bar.
pub(crate) const CHAT_MSG_HEADER_BUBBLE_GAP_PX: f32 = 6.0;

/// Accessibility label identifying each chat message's hover-revealed action and token-usage bar.
pub(crate) const CHAT_MSG_ACTION_BAR_A11Y: &str = "Message actions";

/// Accessibility label prefix identifying a per-message token usage readout placed after the action buttons.
pub(crate) const CHAT_MSG_TOKEN_USAGE_A11Y_PREFIX: &str = "Token usage: ";

/// Compact token suffix appended when formatting fallback estimated per-message token counts.
pub(crate) const CHAT_MSG_TOKEN_USAGE_SUFFIX: &str = " tok";

/// Logical height in pixels for action rows inside the `+` composer popover on desktop viewports.
pub(crate) const CHAT_PLUS_MENU_ROW_DESKTOP_PX: f32 = 34.0;

/// Logical height in pixels for action rows inside the `+` composer popover on compact mobile viewports (`36px`).
pub(crate) const CHAT_PLUS_MENU_ROW_MOBILE_PX: f32 = 36.0;

/// Vertical gap in logical pixels separating top-layer composer popovers from the composer dock top edge.
pub(crate) const CHAT_FLOATING_PORTAL_GAP_PX: f32 = 6.0;

/// Delay in milliseconds before re-measuring top chat chrome and scroll extents after a layout-affecting update.
pub(crate) const CHAT_LAYOUT_RESYNC_DELAY_MS: u64 = 16;

/// Maximum consecutive post-layout resync ticks allowed while waiting for top chrome reveal transitions to settle.
pub(crate) const CHAT_LAYOUT_RESYNC_MAX_TICKS: u8 = 24;

/// Maximum post-layout resync ticks armed on generic pointer clicks without an explicit collapse/expand toggle.
pub(crate) const CHAT_LAYOUT_RESYNC_POINTER_TICKS: u8 = 2;

/// Delay in milliseconds before restoring the opaque background on `bottom_chrome_portal` once the Jump-to-Latest reveal-exit animation finishes.
pub(crate) const CHAT_BOTTOM_PORTAL_RESTORE_DELAY_MS: u64 = 250;

/// Minimum pixel delta that triggers re-applying measured top chrome heights and scroll spacers.
pub(crate) const CHAT_LAYOUT_RESYNC_EPS_PX: f32 = 1.0;

/// Hysteresis threshold in logical pixels above which the Jump to Latest pill appears (`> 64.0px`).
pub(crate) const CHAT_UNREAD_PILL_SHOW_THRESHOLD_PX: f32 = 64.0;

/// Hysteresis threshold in logical pixels at or below which the Jump to Latest pill hides (`<= 28.0px`).
pub(crate) const CHAT_UNREAD_PILL_HIDE_THRESHOLD_PX: f32 = 28.0;

/// Maximum height in logical pixels for the `/` slash command suggestions popover on desktop viewports.
pub(crate) const CHAT_SLASH_POPOVER_MAX_H_DESKTOP_PX: f32 = 280.0;

/// Maximum height in logical pixels for the `/` slash command suggestions popover on compact mobile viewports.
pub(crate) const CHAT_SLASH_POPOVER_MAX_H_MOBILE_PX: f32 = 220.0;

/// Row step size used by `PageUp` and `PageDown` inside the `/` slash command suggestions popover.
pub(crate) const CHAT_SLASH_PAGE_STEP: usize = 5;

/// Fixed width in logical pixels for the floating composer model-picker popover on desktop viewports.
pub(crate) const CHAT_MODEL_PICKER_WIDTH_DESKTOP_PX: f32 = 356.0;

/// Logical height in pixels for selectable profile rows inside the floating composer model-picker on desktop viewports.
pub(crate) const CHAT_MODEL_PICKER_ROW_DESKTOP_PX: f32 = 46.0;

/// Logical height in pixels for selectable profile rows inside the floating composer model-picker on compact mobile viewports.
pub(crate) const CHAT_MODEL_PICKER_ROW_MOBILE_PX: f32 = 50.0;

/// Maximum height in logical pixels for the floating composer model-picker popover on desktop viewports.
pub(crate) const CHAT_MODEL_PICKER_MAX_H_DESKTOP_PX: f32 = 420.0;

/// Maximum height in logical pixels for the floating composer model-picker popover on compact mobile viewports.
pub(crate) const CHAT_MODEL_PICKER_MAX_H_MOBILE_PX: f32 = 340.0;

/// Estimated height reserve in logical pixels for the model picker search bar header.
pub(crate) const CHAT_MODEL_PICKER_HEADER_RESERVE_PX: f32 = 52.0;

/// Estimated extra height reserve in logical pixels when the ephemeral privacy assurance strip is visible.
pub(crate) const CHAT_MODEL_PICKER_PRIVACY_RESERVE_PX: f32 = 76.0;

/// Diameter in logical pixels of the semantic tool-call status indicator (spinner arc, check circle, or alert badge).
pub(crate) const CHAT_CALL_STATUS_ICON_PX: f32 = 14.0;

/// Size in logical pixels of the monochrome tool/MCP/skill category micro-icon inside call tree rows.
pub(crate) const CHAT_CALL_CATEGORY_ICON_PX: f32 = 13.0;

/// Maximum grapheme length for the compact single-line outcome preview shown beneath failed, waiting, or concise non-JSON call rows.
pub(crate) const CHAT_CALL_OUTCOME_PREVIEW_MAX_CHARS: usize = 78;

/// Maximum grapheme length for single-line call header detail summaries.
pub(crate) const CHAT_CALL_HEADER_DETAIL_MAX_CHARS: usize = 120;

/// Prefix glyph rendered ahead of a failed call's compact single-line error summary.
pub(crate) const CHAT_CALL_OUTCOME_ERR_PREFIX: &str = "! ";

/// Comma delimiter joining segments in human-readable multi-call burst summaries.
pub(crate) const CHAT_CALL_BURST_JOIN_SEP: &str = ", ";

/// Empty JSON object literal omitted from expanded tool input panels.
pub(crate) const CHAT_CALL_EMPTY_JSON_OBJ: &str = "{}";

/// Empty JSON array literal omitted from expanded tool input panels.
pub(crate) const CHAT_CALL_EMPTY_JSON_ARR: &str = "[]";

/// Singular English unit word for file counts in English burst summaries.
pub(crate) const CHAT_CALL_WORD_FILE: &str = "file";

/// Plural English unit word for file counts in English burst summaries.
pub(crate) const CHAT_CALL_WORD_FILES: &str = "files";

/// Singular English unit word for command counts in English burst summaries.
pub(crate) const CHAT_CALL_WORD_COMMAND: &str = "command";

/// Plural English unit word for command counts in English burst summaries.
pub(crate) const CHAT_CALL_WORD_COMMANDS: &str = "commands";

/// English past-tense verb for edited files in burst summaries.
pub(crate) const CHAT_CALL_WORD_EDITED: &str = "edited";

/// English past-tense verb for executed shell commands in burst summaries.
pub(crate) const CHAT_CALL_WORD_RAN: &str = "ran";

/// English past-tense verb for search calls in burst summaries.
pub(crate) const CHAT_CALL_WORD_SEARCHED: &str = "searched";

/// Exit code badge prefix rendered inside expanded shell call inspectors.
pub(crate) const CHAT_CALL_EXIT_BADGE_PREFIX: &str = "exit ";

/// Tool name substrings routed to the search magnifying-glass micro-icon in call trees.
pub(crate) const CHAT_CALL_ICON_SEARCH_KEYS: [&str; 5] = ["search", "grep", "find", "web", "fetch"];

/// Tool name substrings routed to the memory database micro-icon in call trees.
pub(crate) const CHAT_CALL_ICON_MEMORY_KEYS: [&str; 3] = ["memory", "recall", "remember"];

/// Tool name substrings routed to the swarm multi-agent micro-icon in call trees.
pub(crate) const CHAT_CALL_ICON_SWARM_KEYS: [&str; 4] = ["swarm", "agent", "subagent", "delegate"];

/// Tool name substrings routed to the terminal micro-icon in call trees.
pub(crate) const CHAT_CALL_ICON_SHELL_KEYS: [&str; 4] = ["command", "shell", "exec", "bash"];

/// Delimiter separating the tool verb from its concise target detail inside display targets.
pub(crate) const CHAT_CALL_TARGET_SEP: &str = " · ";

/// Accessibility label identifying the expanded execution-tree telemetry footer strip.
pub(crate) const CHAT_CALL_TREE_FOOTER_A11Y: &str = "Execution tree telemetry";

/// Expanded full-height cap in logical pixels when toggling a tool call inspector from Preview to Full.
pub(crate) const CHAT_CALL_FULL_MAX_HEIGHT_PX: f32 = 560.0;

/// Left semantic status rail width in logical pixels highlighted on active, failed, or approval-awaiting call rows.
pub(crate) const CHAT_CALL_STATUS_RAIL_W_PX: f32 = 2.0;

/// Square button size in logical pixels for the quick inline copy button on a tool call row.
pub(crate) const CHAT_CALL_QUICK_COPY_BTN_PX: f32 = 22.0;

/// Maximum percentage width allocated to the call verb label so long MCP names never crush detail text on mobile.
pub(crate) const CHAT_CALL_VERB_MAX_WIDTH_PCT: f32 = 45.0;

/// JSON argument key `path` inspected for file and directory tool summaries.
pub(crate) const CHAT_CALL_ARG_KEY_PATH: &str = "path";

/// JSON argument key `file_path` inspected for file tool summaries.
pub(crate) const CHAT_CALL_ARG_KEY_FILE_PATH: &str = "file_path";

/// JSON argument key `old_string` inspected for `edit_file` diff rendering.
pub(crate) const CHAT_CALL_ARG_KEY_OLD_STRING: &str = "old_string";

/// JSON argument key `new_string` inspected for `edit_file` diff rendering.
pub(crate) const CHAT_CALL_ARG_KEY_NEW_STRING: &str = "new_string";

/// JSON argument key `old_text` inspected for `edit_file` diff rendering.
pub(crate) const CHAT_CALL_ARG_KEY_OLD_TEXT: &str = "old_text";

/// JSON argument key `new_text` inspected for `edit_file` diff rendering.
pub(crate) const CHAT_CALL_ARG_KEY_NEW_TEXT: &str = "new_text";

/// JSON argument key `target` inspected for search-and-replace edit arguments.
pub(crate) const CHAT_CALL_ARG_KEY_TARGET: &str = "target";

/// JSON argument key `replacement` inspected for search-and-replace edit arguments.
pub(crate) const CHAT_CALL_ARG_KEY_REPLACEMENT: &str = "replacement";

/// JSON argument key `content` inspected for `write_file` and `read_file` code blocks.
pub(crate) const CHAT_CALL_ARG_KEY_CONTENT: &str = "content";

/// JSON argument key `query` inspected for search tool summaries.
pub(crate) const CHAT_CALL_ARG_KEY_QUERY: &str = "query";

/// JSON argument key `pattern` inspected for search tool summaries.
pub(crate) const CHAT_CALL_ARG_KEY_PATTERN: &str = "pattern";

/// JSON argument key `brief` inspected for subagent spawn summaries.
pub(crate) const CHAT_CALL_ARG_KEY_BRIEF: &str = "brief";

/// JSON argument key `task` inspected for subagent spawn summaries.
pub(crate) const CHAT_CALL_ARG_KEY_TASK: &str = "task";

/// JSON argument key `agent_name` inspected for subagent spawn summaries.
pub(crate) const CHAT_CALL_ARG_KEY_AGENT_NAME: &str = "agent_name";

/// JSON argument key `name` inspected for skill, agent, and MCP tool summaries.
pub(crate) const CHAT_CALL_ARG_KEY_NAME: &str = "name";

/// JSON argument key `skill` inspected for skill load summaries.
pub(crate) const CHAT_CALL_ARG_KEY_SKILL: &str = "skill";

/// JSON argument key `start_line` inspected for bounded `read_file` summaries.
pub(crate) const CHAT_CALL_ARG_KEY_START_LINE: &str = "start_line";

/// JSON argument key `end_line` inspected for bounded `read_file` summaries.
pub(crate) const CHAT_CALL_ARG_KEY_END_LINE: &str = "end_line";

/// JSON argument key `url` inspected for web and MCP call summaries.
pub(crate) const CHAT_CALL_ARG_KEY_URL: &str = "url";

/// JSON payload key `error` extracted for clean single-line error previews.
pub(crate) const CHAT_CALL_ARG_KEY_ERROR: &str = "error";

/// JSON payload key `message` extracted for clean single-line error previews.
pub(crate) const CHAT_CALL_ARG_KEY_MESSAGE: &str = "message";

/// Prefix of wire-only live screen share annotations stripped from visible chat bubbles.
pub(crate) const CHAT_SANITIZE_SCREEN_PREFIX: &str = "[Live Screen Share attached";

/// Prefix of wire-only live camera annotations stripped from visible chat bubbles.
pub(crate) const CHAT_SANITIZE_CAMERA_PREFIX: &str = "[Live Camera attached";

/// Error boundary name prefix isolating expanded tool call inspector views.
pub(crate) const CHAT_CALL_INSPECTOR_BOUNDARY_PREFIX: &str = "call-inspector-";
