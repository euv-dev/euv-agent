/// Canonical binary name displayed in CLI version and help output.
pub(crate) const CLI_BIN_NAME: &str = "euv-agent-cli";

/// Crate semantic version compiled from `Cargo.toml`.
pub(crate) const CLI_PKG_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Short workspace directory flag.
pub(crate) const FLAG_WORKSPACE_SHORT: &str = "-w";

/// Long workspace directory flag.
pub(crate) const FLAG_WORKSPACE_LONG: &str = "--workspace";

/// Short model profile flag.
pub(crate) const FLAG_MODEL_SHORT: &str = "-m";

/// Long model profile flag.
pub(crate) const FLAG_MODEL_LONG: &str = "--model";

/// Permission mode flag.
pub(crate) const FLAG_MODE_LONG: &str = "--mode";

/// Unattended YOLO permission flag.
pub(crate) const FLAG_YOLO_LONG: &str = "--yolo";

/// Explicit thread selector flag.
pub(crate) const FLAG_THREAD_LONG: &str = "--thread";

/// Continue active persisted thread flag.
pub(crate) const FLAG_CONTINUE_LONG: &str = "--continue";

/// Create new thread on launch flag.
pub(crate) const FLAG_NEW_LONG: &str = "--new";

/// Custom persistent configuration directory flag.
pub(crate) const FLAG_CONFIG_DIR_LONG: &str = "--config-dir";

/// Structured single-document JSON output flag.
pub(crate) const FLAG_JSON_LONG: &str = "--json";

/// Streaming NDJSON event output flag.
pub(crate) const FLAG_STREAM_JSON_LONG: &str = "--stream-json";

/// Non-interactive automation mode flag.
pub(crate) const FLAG_NON_INTERACTIVE_LONG: &str = "--non-interactive";

/// Disable ANSI terminal color output flag.
pub(crate) const FLAG_NO_COLOR_LONG: &str = "--no-color";

/// Suppress non-essential status lines flag.
pub(crate) const FLAG_QUIET_LONG: &str = "--quiet";

/// Verbose reasoning and telemetry output flag.
pub(crate) const FLAG_VERBOSE_LONG: &str = "--verbose";

/// Explicit confirmation flag for unsafe sandbox modes.
pub(crate) const FLAG_CONFIRM_LONG: &str = "--confirm";

/// Short prompt flag for one-shot runs.
pub(crate) const FLAG_PROMPT_SHORT: &str = "-p";

/// Long prompt flag for one-shot runs.
pub(crate) const FLAG_PROMPT_LONG: &str = "--prompt";

/// Short version flag.
pub(crate) const FLAG_VERSION_SHORT: &str = "-V";

/// Long version flag.
pub(crate) const FLAG_VERSION_LONG: &str = "--version";

/// Short help flag.
pub(crate) const FLAG_HELP_SHORT: &str = "-h";

/// Long help flag.
pub(crate) const FLAG_HELP_LONG: &str = "--help";

/// End-of-flags delimiter.
pub(crate) const FLAG_DOUBLE_DASH: &str = "--";

/// Stdin prompt flag for `run`.
pub(crate) const FLAG_STDIN_LONG: &str = "--stdin";

/// Short bind address flag for `host`.
pub(crate) const FLAG_BIND_SHORT: &str = "-b";

/// Long bind address flag for `host`.
pub(crate) const FLAG_BIND_LONG: &str = "--bind";

/// Short pairing token flag for `host`.
pub(crate) const FLAG_TOKEN_SHORT: &str = "-t";

/// Long pairing token flag for `host`.
pub(crate) const FLAG_TOKEN_LONG: &str = "--token";

/// ASCII QR display flag for `host`.
pub(crate) const FLAG_QR_LONG: &str = "--qr";

/// Explicit ASCII QR display alias flag for `host`.
pub(crate) const FLAG_SHOW_QR_LONG: &str = "--show-qr";

/// Thread title flag for `threads new`.
pub(crate) const FLAG_TITLE_LONG: &str = "--title";

/// Short format flag for `threads export`.
pub(crate) const FLAG_FORMAT_SHORT: &str = "-f";

/// Long format flag for `threads export`.
pub(crate) const FLAG_FORMAT_LONG: &str = "--format";

/// Base URL flag for `models add`.
pub(crate) const FLAG_BASE_URL_LONG: &str = "--base-url";

/// Model ID flag for `models add`.
pub(crate) const FLAG_MODEL_ID_LONG: &str = "--model-id";

/// API key flag for `models add`.
pub(crate) const FLAG_API_KEY_LONG: &str = "--api-key";

/// Wire protocol dialect flag for `models add`.
pub(crate) const FLAG_WIRE_API_LONG: &str = "--wire-api";

/// One-shot sandbox bypass flag for `approvals approve`.
pub(crate) const FLAG_BYPASS_SANDBOX_LONG: &str = "--bypass-sandbox";

/// Top-level command `chat`.
pub(crate) const CMD_CHAT: &str = "chat";

/// Top-level command `run`.
pub(crate) const CMD_RUN: &str = "run";

/// Top-level command `host`.
pub(crate) const CMD_HOST: &str = "host";

/// Top-level command `threads`.
pub(crate) const CMD_THREADS: &str = "threads";

/// Top-level command `models`.
pub(crate) const CMD_MODELS: &str = "models";

/// Top-level command `peers`.
pub(crate) const CMD_PEERS: &str = "peers";

/// Top-level command `approvals`.
pub(crate) const CMD_APPROVALS: &str = "approvals";

/// Top-level command `sandbox`.
pub(crate) const CMD_SANDBOX: &str = "sandbox";

/// Top-level command `plugins`.
pub(crate) const CMD_PLUGINS: &str = "plugins";

/// Top-level command `mcp`.
pub(crate) const CMD_MCP: &str = "mcp";

/// Top-level command `status`.
pub(crate) const CMD_STATUS: &str = "status";

/// Top-level command `version`.
pub(crate) const CMD_VERSION: &str = "version";

/// Top-level command `help`.
pub(crate) const CMD_HELP_SUB: &str = "help";

/// Subcommand `list`.
pub(crate) const SUB_LIST: &str = "list";

/// Subcommand `show`.
pub(crate) const SUB_SHOW: &str = "show";

/// Subcommand `new`.
pub(crate) const SUB_NEW: &str = "new";

/// Subcommand `delete`.
pub(crate) const SUB_DELETE: &str = "delete";

/// Subcommand `export`.
pub(crate) const SUB_EXPORT: &str = "export";

/// Subcommand `use`.
pub(crate) const SUB_USE: &str = "use";

/// Subcommand `use-remote`.
pub(crate) const SUB_USE_REMOTE: &str = "use-remote";

/// Subcommand `add`.
pub(crate) const SUB_ADD: &str = "add";

/// Subcommand `remove`.
pub(crate) const SUB_REMOVE: &str = "remove";

/// Subcommand `refresh-remote`.
pub(crate) const SUB_REFRESH_REMOTE: &str = "refresh-remote";

/// Subcommand `pair`.
pub(crate) const SUB_PAIR: &str = "pair";

/// Subcommand `connect`.
pub(crate) const SUB_CONNECT: &str = "connect";

/// Subcommand `disconnect`.
pub(crate) const SUB_DISCONNECT: &str = "disconnect";

/// Subcommand `models`.
pub(crate) const SUB_MODELS: &str = "models";

/// Subcommand `revoke-lease`.
pub(crate) const SUB_REVOKE_LEASE: &str = "revoke-lease";

/// Subcommand `approve`.
pub(crate) const SUB_APPROVE: &str = "approve";

/// Subcommand `deny`.
pub(crate) const SUB_DENY: &str = "deny";

/// Subcommand `status`.
pub(crate) const SUB_STATUS: &str = "status";

/// Subcommand `set`.
pub(crate) const SUB_SET: &str = "set";

/// Subcommand `enable`.
pub(crate) const SUB_ENABLE: &str = "enable";

/// Subcommand `disable`.
pub(crate) const SUB_DISABLE: &str = "disable";

/// Default export format label (`markdown`).
pub(crate) const DEFAULT_EXPORT_FORMAT: &str = "markdown";

/// Diagnostic returned when a flag requires an argument value.
pub(crate) const ERR_MISSING_FLAG_VALUE: &str = "missing required value for flag";

/// Diagnostic returned when an unrecognized CLI flag is supplied.
pub(crate) const ERR_UNKNOWN_FLAG: &str = "unknown flag";

/// Diagnostic returned when `--mode` receives an invalid permission mode string.
pub(crate) const ERR_INVALID_PERMISSION_MODE: &str =
    "invalid permission mode (expected ask, plan, accept-edits, auto, or yolo)";

/// Diagnostic returned when `threads show` omits `<thread_id>`.
pub(crate) const ERR_THREADS_SHOW_MISSING_ID: &str =
    "usage: euv-agent-cli threads show <thread_id>";

/// Diagnostic returned when `threads delete` omits `<thread_id>`.
pub(crate) const ERR_THREADS_DELETE_MISSING_ID: &str =
    "usage: euv-agent-cli threads delete <thread_id>";

/// Diagnostic returned when `models use` omits `<profile_id>`.
pub(crate) const ERR_MODELS_USE_MISSING_ID: &str = "usage: euv-agent-cli models use <profile_id>";

/// Diagnostic returned when `models use-remote` omits `<peer_id>` or `<profile_id>`.
pub(crate) const ERR_MODELS_USE_REMOTE_USAGE: &str =
    "usage: euv-agent-cli models use-remote <peer_id> <profile_id>";

/// Diagnostic returned when `models add` omits `<base_url>` or `<model_id>`.
pub(crate) const ERR_MODELS_ADD_USAGE: &str =
    "usage: euv-agent-cli models add <base_url> <model_id> [api_key] [--wire-api <dialect>]";

/// Diagnostic returned when `models remove` omits `<profile_id>`.
pub(crate) const ERR_MODELS_REMOVE_MISSING_ID: &str =
    "usage: euv-agent-cli models remove <profile_id>";

/// Diagnostic returned when `peers pair` omits `<uri>`.
pub(crate) const ERR_PEERS_PAIR_MISSING_URI: &str = "usage: euv-agent-cli peers pair <uri>";

/// Diagnostic returned when `peers connect` omits `<peer_id>`.
pub(crate) const ERR_PEERS_CONNECT_MISSING_ID: &str =
    "usage: euv-agent-cli peers connect <peer_id>";

/// Diagnostic returned when `approvals approve` omits `<approval_id>`.
pub(crate) const ERR_APPROVALS_APPROVE_MISSING_ID: &str =
    "usage: euv-agent-cli approvals approve <approval_id> [--bypass-sandbox]";

/// Diagnostic returned when `approvals deny` omits `<approval_id>`.
pub(crate) const ERR_APPROVALS_DENY_MISSING_ID: &str =
    "usage: euv-agent-cli approvals deny <approval_id>";

/// Diagnostic returned when `sandbox set` omits `<mode>`.
pub(crate) const ERR_SANDBOX_SET_MISSING_MODE: &str = "usage: euv-agent-cli sandbox set <read_only|workspace_write|restricted|full_access|disabled> [--confirm]";

/// Diagnostic returned when `plugins enable` omits `<plugin_id>`.
pub(crate) const ERR_PLUGINS_ENABLE_MISSING_ID: &str =
    "usage: euv-agent-cli plugins enable <plugin_id>";

/// Diagnostic returned when `plugins disable` omits `<plugin_id>`.
pub(crate) const ERR_PLUGINS_DISABLE_MISSING_ID: &str =
    "usage: euv-agent-cli plugins disable <plugin_id>";

/// Complete human-readable CLI help manual rendered by `--help` / `-h`.
pub(crate) const CLI_HELP_TEXT: &str = r#"euv-agent-cli — Cross-platform terminal CLI, REPL, JSON runner, and peer bridge host

USAGE:
  euv-agent-cli [GLOBAL FLAGS] [COMMAND] [ARGS...]
  euv-agent-cli [GLOBAL FLAGS] "<prompt>"
  euv-agent-cli [GLOBAL FLAGS] -p <prompt|->

COMMANDS:
  chat                                           Interactive terminal REPL (default on TTY)
  run [<prompt> | --stdin]                       Run a single prompt turn and exit
  host [--bind <addr>] [--token <tok>] [--qr]    Start headless remote-peer bridge daemon
  threads <list|show|new|delete|export>          Manage persisted conversation threads
  models <list|use|use-remote|add|remove|refresh-remote>
                                                 Manage local and paired remote models
  peers <list|pair|connect|disconnect|models|revoke-lease>
                                                 Manage paired remote PC peers and leases
  approvals <list|approve|deny>                  Inspect or resolve pending tool approvals
  sandbox <status|set <mode>>                    Inspect or update sandbox confinement mode
  plugins <list|enable <id>|disable <id>>        Manage microkernel plugins
  mcp <list|status>                              Inspect discovered local MCP servers
  status                                         Print active session status snapshot
  version                                        Print CLI version
  help                                           Print this help message

GLOBAL FLAGS:
  -w, --workspace <dir>         Override active workspace root directory
  -m, --model <id>              Override active model profile identifier
      --mode <ask|plan|auto|yolo>
                                Override session permission mode
      --yolo                    Enable unattended YOLO permission mode
      --thread <id>             Target a specific persisted thread identifier
      --continue                Resume the latest persisted active thread
      --new                     Start a fresh conversation thread
      --config-dir <dir>        Override persistent config directory (~/.euv-agent)
      --json                    Emit structured JSON output
      --stream-json             Emit 1-JSON-object-per-line NDJSON SessionEvent stream
      --non-interactive         Never prompt interactively (exit 3 on approval gate)
      --no-color                Disable ANSI terminal styling
      --quiet                   Suppress non-essential status headers and footers
      --verbose                 Print extended reasoning and telemetry diagnostics
      --confirm                 Confirm elevated sandbox actions (full_access/disabled)
  -p, --prompt <text|->         Execute one-shot prompt (use '-' to read from stdin)
  -V, --version                 Print CLI version and exit
  -h, --help                    Print help text and exit

EXIT CODES:
  0    Success
  1    Runtime or transport error
  2    Invalid CLI arguments or usage error
  3    Approval required or denied in non-interactive / gated turn
  130  Interrupted or cancelled"#;
