/// Page title for the Agent Chat workspace.
pub const CHAT_PAGE_TITLE: &str = "Agent Workspace";

/// Page subtitle summarizing zero built-ins and progressive disclosure.
pub const CHAT_PAGE_SUBTITLE: &str = "Zero built-in skills or prompts · Mainstream progressive loading · PC <-> Mobile interop · YOLO & Antigravity Swarm";

/// Page eyebrow label.
pub const CHAT_PAGE_EYEBROW: &str = "NATIVE EUV AGENT CLIENT";

/// Page header badge text.
pub const CHAT_PAGE_BADGE: &str = "0 Built-ins";

/// Empty chat state headline.
pub const CHAT_EMPTY_TITLE: &str = "No built-in prompts or skills loaded";

/// Empty chat state guidance description.
pub const CHAT_EMPTY_SUBTITLE: &str = "All modes and actions run via / commands: /yolo, /mode, /model set, /mcp, /skills, /run, /clone, /swarm, /help.";

/// Composer input placeholder hint.
pub const CHAT_COMPOSER_PLACEHOLDER: &str =
    "Message or /command (/yolo, /mode, /model set, /mcp, /skills, /run, /swarm, /help)...";

/// Hermes slash-command autocomplete entries: `(trigger, usage_hint, instant_exec)`.
pub const HERMES_SLASH_SUGGESTIONS: [(&str, &str, bool); 17] = [
    (
        "/yolo",
        "/yolo [on|off] — toggle YOLO approval bypass",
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
