/// Slash command trigger toggling or configuring YOLO mode.
pub const CMD_YOLO: &str = "/yolo";

/// Slash command trigger inspecting or switching permission mode.
pub const CMD_PERMISSIONS: &str = "/permissions";

/// Hermes-aligned alias for `/permissions` switching execution mode (`/mode ask|plan|auto|yolo`).
pub const CMD_MODE: &str = "/mode";

/// Quick Hermes slash command switching to ask-before-write mode.
pub const CMD_ASK: &str = "/ask";

/// Quick Hermes slash command switching to auto-safe mode.
pub const CMD_AUTO: &str = "/auto";

/// Alias for `/permissions`.
pub const CMD_PERMISSION: &str = "/permission";

/// Slash command trigger switching to read-only plan mode.
pub const CMD_PLAN: &str = "/plan";

/// Slash command trigger selecting or displaying the active model.
pub const CMD_MODEL: &str = "/model";

/// Slash command trigger opening the custom model and provider configuration panel.
pub const CMD_MODELS: &str = "/models";

/// Slash command trigger configuring reasoning effort level.
pub const CMD_EFFORT: &str = "/effort";

/// Slash command trigger switching mainstream agent CLI harness.
pub const CMD_HARNESS: &str = "/harness";

/// Slash command trigger compacting conversation history.
pub const CMD_COMPACT: &str = "/compact";

/// Slash command trigger inspecting or mutating the active Mission Charter and coordination rules.
pub const CMD_CHARTER: &str = "/charter";

/// Alias for `/charter` inspecting or mutating societal-rule coordination state.
pub const CMD_COORD: &str = "/coord";

/// Slash command trigger clearing the active session.
pub const CMD_CLEAR: &str = "/clear";

/// Alias for `/clear`.
pub const CMD_RESET: &str = "/reset";

/// Alias for starting a fresh session.
pub const CMD_NEW: &str = "/new";

/// Slash command trigger printing runtime status and context metrics.
pub const CMD_STATUS: &str = "/status";

/// Alias for inspecting progressive context budget.
pub const CMD_CONTEXT: &str = "/context";

/// Alias for inspecting token usage and cost summary.
pub const CMD_COST: &str = "/cost";

/// Hermes alias for inspecting session usage and status.
pub const CMD_USAGE: &str = "/usage";

/// Slash command trigger showing workspace or file diffs.
pub const CMD_DIFF: &str = "/diff";

/// Slash command trigger cloning a git repository into the workspace.
pub const CMD_CLONE: &str = "/clone";

/// Slash command trigger listing a directory.
pub const CMD_LS: &str = "/ls";

/// Slash command trigger displaying a directory tree.
pub const CMD_TREE: &str = "/tree";

/// Slash command trigger reading and previewing a code file.
pub const CMD_READ: &str = "/read";

/// Alias for `/read`.
pub const CMD_OPEN: &str = "/open";

/// Alias for `/read`.
pub const CMD_PREVIEW: &str = "/preview";

/// Slash command trigger editing a workspace file.
pub const CMD_EDIT: &str = "/edit";

/// Slash command trigger executing a shell command.
pub const CMD_EXEC: &str = "/exec";

/// Hermes alias for executing a workspace shell command (`/run <cmd>`).
pub const CMD_RUN: &str = "/run";

/// Slash command trigger executing a git subcommand.
pub const CMD_GIT: &str = "/git";

/// Slash command trigger searching code in the workspace.
pub const CMD_SEARCH: &str = "/search";

/// Slash command trigger inspecting discovered progressive rules.
pub const CMD_RULES: &str = "/rules";

/// Alias for `/rules` aligned with Claude Code and Gemini CLI.
pub const CMD_MEMORY: &str = "/memory";

/// Slash command trigger listing discovered Tier 0 skills.
pub const CMD_SKILLS: &str = "/skills";

/// Slash command trigger inspecting discovered local MCP servers (read-only).
pub const CMD_MCP: &str = "/mcp";

/// Subcommand verb configuring a model profile directly via `/model set ...`.
pub const SUBCMD_SET: &str = "set";

/// Slash command trigger loading or unloading an individual skill.
pub const CMD_SKILL: &str = "/skill";

/// Slash command trigger rescanning workspace and user rules/skills.
pub const CMD_RELOAD: &str = "/reload";

/// Slash command trigger controlling Antigravity Swarm mode.
pub const CMD_SWARM: &str = "/swarm";

/// Slash command trigger connecting to a remote PC or Mobile peer node.
pub const CMD_CONNECT: &str = "/connect";

/// Slash command trigger disconnecting from the active remote peer.
pub const CMD_DISCONNECT: &str = "/disconnect";

/// Slash command trigger starting or inspecting the local peer bridge host.
pub const CMD_HOST: &str = "/host";

/// Slash command trigger inspecting connected peer status.
pub const CMD_PEERS: &str = "/peers";

/// Alias for triggering peer state synchronization.
pub const CMD_SYNC: &str = "/sync";

/// Slash command trigger displaying supported commands.
pub const CMD_HELP: &str = "/help";

/// Slash command trigger opening the Settings & Peer Interop modal.
pub const CMD_SETTINGS: &str = "/settings";

/// Slash command trigger toggling or selecting Light/Dark theme mode (`/theme [light|dark]`).
pub const CMD_THEME: &str = "/theme";

/// Theme argument token for Light mode.
pub const THEME_WORD_LIGHT: &str = "light";

/// Theme argument token for Dark mode.
pub const THEME_WORD_DARK: &str = "dark";

/// Subcommand verb loading a Tier 1 skill.
pub const SUBCMD_LOAD: &str = "load";

/// Subcommand verb unloading a Tier 1 skill.
pub const SUBCMD_UNLOAD: &str = "unload";

/// Swarm subcommand verb querying roster and board status.
pub const SWARM_SUB_STATUS: &str = "status";

/// Swarm subcommand verb setting the swarm title.
pub const SWARM_SUB_TITLE: &str = "title";

/// Swarm subcommand verb spawning workers.
pub const SWARM_SUB_ADD: &str = "add";

/// Swarm subcommand verb posting on the shared board.
pub const SWARM_SUB_POST: &str = "post";

/// Swarm subcommand verb killing a worker.
pub const SWARM_SUB_KILL: &str = "kill";

/// Swarm subcommand verb listing available models.
pub const SWARM_SUB_MODELS: &str = "models";

/// Flag setting swarm worker workspace isolation mode.
pub const SWARM_FLAG_WORKSPACE: &str = "--workspace";

/// Flag setting homogeneous worker copy count.
pub const SWARM_FLAG_COUNT: &str = "--count";

/// Flag setting sharded task list (comma-separated).
pub const SWARM_FLAG_TASKS: &str = "--tasks";

/// Flag setting conversation fork source member.
pub const SWARM_FLAG_FORK: &str = "--fork";

/// Flag setting public worker assignment brief.
pub const SWARM_FLAG_BRIEF: &str = "--brief";

/// Positive boolean text token for `/yolo on`.
pub const BOOL_WORD_ON: &str = "on";

/// Positive boolean text token for `/yolo true`.
pub const BOOL_WORD_TRUE: &str = "true";

/// Positive boolean text token for `/yolo enable`.
pub const BOOL_WORD_ENABLE: &str = "enable";

/// Negative boolean text token for `/yolo off`.
pub const BOOL_WORD_OFF: &str = "off";

/// Negative boolean text token for `/yolo false`.
pub const BOOL_WORD_FALSE: &str = "false";

/// Negative boolean text token for `/yolo disable`.
pub const BOOL_WORD_DISABLE: &str = "disable";

/// Category name for execution and permission commands.
pub const CAT_EXECUTION: &str = "Execution & Permissions";

/// Category name for workspace code operations.
pub const CAT_WORKSPACE: &str = "Workspace & Code";

/// Category name for progressive rules and skills commands.
pub const CAT_PROGRESSIVE: &str = "Progressive Loading";

/// Category name for Antigravity Swarm commands.
pub const CAT_SWARM: &str = "Antigravity Swarm";

/// Category name for PC-Mobile peer interop commands.
pub const CAT_INTEROP: &str = "PC <-> Mobile Interop";

/// Category name for session management commands.
pub const CAT_SESSION: &str = "Session & Context";

/// Error returned when a slash command is missing a required argument.
pub const ERR_CMD_MISSING_ARG: &str = "missing required command argument";

/// Error returned when an unrecognized permission mode is supplied.
pub const ERR_CMD_INVALID_PERM: &str =
    "unrecognized permission mode; expected ask, plan, accept-edits, auto, or yolo";

/// Error returned when an unrecognized harness name is supplied.
pub const ERR_CMD_INVALID_HARNESS: &str =
    "unrecognized harness; expected native, claude, codex, gemini, agy, or opencode";

/// Error returned when an unrecognized swarm subcommand or flag value is supplied.
pub const ERR_CMD_INVALID_SWARM: &str =
    "invalid /swarm usage; expected status, title, add, post, kill, or models";

/// Error returned when an unrecognized slash command is entered.
pub const ERR_CMD_UNKNOWN: &str =
    "unknown slash command; run /help to view mainstream supported commands";

/// Error returned when `/skill` subcommand is neither `load` nor `unload`.
pub const ERR_CMD_INVALID_SKILL_OP: &str = "expected `/skill load <id>` or `/skill unload <id>`";

/// Error returned when `/yolo` receives an unrecognized toggle argument.
pub const ERR_CMD_INVALID_YOLO_ARG: &str = "expected `/yolo`, `/yolo on`, or `/yolo off`";

/// Slash command trigger switching or displaying the active UI locale (`/lang [auto|en|zh-cn|...]`).
pub const CMD_LANG: &str = "/lang";

/// Alias for `/lang`.
pub const CMD_LANGUAGE: &str = "/language";

/// Slash command trigger inspecting or switching the active workspace directory (`/workspace [path]`).
pub const CMD_WORKSPACE: &str = "/workspace";

/// Short alias for `/workspace`.
pub const CMD_CD: &str = "/cd";

/// Slash command trigger creating, listing, or deleting session snapshots (`/snapshot [label|save|list|delete <id>]`).
pub const CMD_SNAPSHOT: &str = "/snapshot";

/// Slash command trigger listing persisted session snapshots with restore actions.
pub const CMD_SNAPSHOTS: &str = "/snapshots";

/// Slash command trigger rolling back the active session to a captured snapshot (`/rollback [id|latest|N]`).
pub const CMD_ROLLBACK: &str = "/rollback";

/// Slash command trigger inspecting or configuring the cross-platform execution sandbox (`/sandbox [status|mode|audit|check]`).
pub const CMD_SANDBOX: &str = "/sandbox";

/// Slash command trigger cancelling the active LLM turn or orchestrator workflow (`/cancel [node_id]`).
pub const CMD_CANCEL: &str = "/cancel";

/// Alias for `/cancel`.
pub const CMD_STOP: &str = "/stop";

/// Slash command trigger retrying the most recent failed user turn (`/retry [prompt]`).
pub const CMD_RETRY: &str = "/retry";

/// Slash command trigger exporting the current conversation or opening the export modal (`/export [format]`).
pub const CMD_EXPORT: &str = "/export";

/// Slash command trigger listing, enabling, disabling, or opening plugins (`/plugins [list|enable <id>|disable <id>]`).
pub const CMD_PLUGINS: &str = "/plugins";

/// Slash command trigger checking, downloading, or applying GitHub Release updates (`/update [check|status|wasm|installer|install|cancel|restore]`).
pub const CMD_UPDATE: &str = "/update";

/// Subcommand verb saving a new session snapshot.
pub const SUBCMD_SAVE: &str = "save";

/// Subcommand verb listing items in `/snapshot` or `/plugins`.
pub const SUBCMD_LIST: &str = "list";

/// Subcommand verb deleting an item in `/snapshot`.
pub const SUBCMD_DELETE: &str = "delete";

/// Short alias for `delete` in `/snapshot`.
pub const SUBCMD_RM: &str = "rm";

/// Subcommand verb inspecting or executing an orchestrator workflow via `/run workflow`.
pub const SUBCMD_WORKFLOW: &str = "workflow";

/// Ordered list of all canonical slash commands and primary aliases used for fuzzy unknown-command suggestions.
pub(crate) const ALL_KNOWN_SLASH_COMMANDS: &[&str] = &[
    CMD_ASK,
    CMD_AUTO,
    CMD_CANCEL,
    CMD_CD,
    CMD_CHARTER,
    CMD_CLEAR,
    CMD_CLONE,
    CMD_COMPACT,
    CMD_CONNECT,
    CMD_CONTEXT,
    CMD_COORD,
    CMD_COST,
    CMD_DIFF,
    CMD_DISCONNECT,
    CMD_EDIT,
    CMD_EFFORT,
    CMD_EXEC,
    CMD_EXPORT,
    CMD_GIT,
    CMD_HARNESS,
    CMD_HELP,
    CMD_HOST,
    CMD_LANG,
    CMD_LANGUAGE,
    CMD_LOAD_HINT,
    CMD_LS,
    CMD_MCP,
    CMD_MEMORY,
    CMD_MODE,
    CMD_MODEL,
    CMD_MODELS,
    CMD_NEW,
    CMD_OPEN,
    CMD_PEERS,
    CMD_PERMISSION,
    CMD_PERMISSIONS,
    CMD_PLAN,
    CMD_PLUGINS,
    CMD_PREVIEW,
    CMD_READ,
    CMD_RELOAD,
    CMD_RESET,
    CMD_RETRY,
    CMD_ROLLBACK,
    CMD_RULES,
    CMD_RUN,
    CMD_SANDBOX,
    CMD_SEARCH,
    CMD_SETTINGS,
    CMD_SKILL,
    CMD_SKILLS,
    CMD_SNAPSHOT,
    CMD_SNAPSHOTS,
    CMD_STATUS,
    CMD_STOP,
    CMD_SWARM,
    CMD_SYNC,
    CMD_THEME,
    CMD_TREE,
    CMD_UPDATE,
    CMD_USAGE,
    CMD_WORKSPACE,
    CMD_YOLO,
];

/// Supplemental plugin trigger included in fuzzy suggestions.
pub(crate) const CMD_LOAD_HINT: &str = "/plugin";

/// Prefix tokens whose remainder may legitimately contain raw shell `&&` or `;` operators.
pub(crate) const RAW_SHELL_CHAIN_PREFIXES: &[&str] =
    &[CMD_EXEC, CMD_RUN, CMD_GIT, CMD_EDIT, CMD_SEARCH];

/// Maximum edit distance accepted when proposing a "Did you mean" slash command suggestion.
pub(crate) const MAX_CMD_SUGGESTION_DISTANCE: usize = 3;

/// Markdown code fence delimiter preventing multi-line prompt blocks inside fences from splitting as commands.
pub(crate) const CMD_FENCE_MARKER: &str = "```";

/// Chained command logical-AND separator outside quotes.
pub(crate) const CMD_CHAIN_AND: &str = "&&";
