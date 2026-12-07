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
pub const HERMES_SLASH_SUGGESTIONS: [(&str, &str, bool); 18] = [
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
    ("/plan", "/plan — switch to read-only plan mode", true),
    ("/ask", "/ask — ask before writes & commands", true),
    ("/auto", "/auto — auto-approve safe workspace actions", true),
    (
        "/model",
        "/model set <url> <id> [key] — configure or switch model",
        false,
    ),
    ("/models", "/models — open atomic model form", true),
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
        "/swarm",
        "/swarm <status|add|post|kill> — manage Swarm",
        false,
    ),
    ("/settings", "/settings — open Peer & Theme settings", true),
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
    "Every AI-emitted ```euv-ui block renders as interactive euv-ui native controls";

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
pub const CHAT_DYNAMIC_EMPTY_DESC: &str = "Run /status, /help, /permissions, /diff, or emit an ```euv-ui JSON block to render live native components here.";

/// Idle mic dictation pill label in the chat voice control strip.
pub const CHAT_VOICE_BTN_DICTATE: &str = "Dictate";

/// Active recording pill label in the chat voice control strip.
pub const CHAT_VOICE_BTN_RECORDING: &str = "Recording… Tap to transcribe";

/// Busy transcribing pill label in the chat voice control strip.
pub const CHAT_VOICE_BTN_TRANSCRIBING: &str = "Transcribing…";

/// Idle speak-latest pill label in the chat voice control strip.
pub const CHAT_VOICE_BTN_SPEAK_LATEST: &str = "Speak Latest";

/// Active stop-speaking pill label in the chat voice control strip.
pub const CHAT_VOICE_BTN_STOP_SPEAKING: &str = "Stop Speaking";

/// Accessibility label for the chat voice control strip container.
pub const CHAT_VOICE_A11Y_BAR: &str = "Voice controls";

/// Accessibility label for the mic dictation toggle pill.
pub const CHAT_VOICE_A11Y_MIC: &str = "Toggle voice dictation";

/// Accessibility label for the speak-latest / stop-speaking pill.
pub const CHAT_VOICE_A11Y_SPEAK: &str = "Speak latest assistant reply or stop playback";

/// Compact composer strip pill label when send dispatch mode is `Queue`.
pub const CHAT_DISPATCH_QUEUE_PILL: &str = "Send: Queue";

/// Compact composer strip pill label when send dispatch mode is `Interrupt`.
pub const CHAT_DISPATCH_INTERRUPT_PILL: &str = "Send: Interrupt";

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

/// Unified height in logical pixels for every chip in the chat composer toolbar.
pub const CHAT_TOOLBAR_CHIP_HEIGHT_PX: f32 = 28.0;

/// Unified horizontal padding in logical pixels for every chip in the chat composer toolbar.
pub const CHAT_TOOLBAR_CHIP_PAD_X_PX: f32 = 10.0;

/// Unified vector icon edge size in logical pixels for every chip in the chat composer toolbar.
pub const CHAT_TOOLBAR_CHIP_ICON_PX: f32 = 13.0;

/// Unified icon-to-label gap in logical pixels inside every chip in the chat composer toolbar.
pub const CHAT_TOOLBAR_CHIP_GAP_PX: f32 = 6.0;

/// Unified label font size in logical pixels for every chip in the chat composer toolbar.
pub const CHAT_TOOLBAR_CHIP_FONT_PX: f32 = 12.0;

/// Horizontal and vertical wrap gap in logical pixels between chips in the chat composer toolbar.
pub const CHAT_TOOLBAR_ROW_GAP_PX: f32 = 6.0;
