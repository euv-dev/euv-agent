/// Slash command trigger for listing or switching conversation threads.
pub const SLASH_THREADS: &str = "/threads";

/// Slash command trigger for exiting an interactive session or REPL.
pub const SLASH_EXIT: &str = "/exit";

/// Alias slash command trigger for exiting an interactive session or REPL.
pub const SLASH_QUIT: &str = "/quit";

/// Slash command trigger for immediately revoking an active ephemeral model lease.
pub const SLASH_REVOKE: &str = "/revoke";

/// Slash command trigger alias for listing workspace directory contents.
pub const SLASH_LIST: &str = "/list";

/// Slash command trigger for autonomous goal execution mode.
pub const SLASH_GOAL: &str = "/goal";

/// Slash command trigger for recurring loop execution mode.
pub const SLASH_LOOP: &str = "/loop";

/// Slash command trigger for inline swarm mode.
pub const SLASH_SWARM: &str = "/swarm";

/// Slash command trigger for read-only plan mode.
pub const SLASH_PLAN: &str = "/plan";

/// Subcommand keyword `list`.
pub(crate) const SUB_LIST: &str = "list";

/// Subcommand keyword `switch`.
pub(crate) const SUB_SWITCH: &str = "switch";

/// Subcommand keyword `delete`.
pub(crate) const SUB_DELETE: &str = "delete";

/// Subcommand keyword `enable`.
pub(crate) const SUB_ENABLE: &str = "enable";

/// Subcommand keyword `disable`.
pub(crate) const SUB_DISABLE: &str = "disable";

/// Subcommand keyword `status`.
pub(crate) const SUB_STATUS: &str = "status";

/// Subcommand keyword `mode`.
pub(crate) const SUB_MODE: &str = "mode";

/// Subcommand keyword `audit`.
pub(crate) const SUB_AUDIT: &str = "audit";

/// Subcommand keyword `check`.
pub(crate) const SUB_CHECK: &str = "check";

/// Subcommand keyword `save`.
pub(crate) const SUB_SAVE: &str = "save";

/// Subcommand keyword `start`.
pub(crate) const SUB_START: &str = "start";

/// Subcommand keyword `stop`.
pub(crate) const SUB_STOP: &str = "stop";

/// Subcommand keyword `uri`.
pub(crate) const SUB_URI: &str = "uri";

/// Subcommand keyword `goal`.
pub(crate) const SUB_GOAL: &str = "goal";

/// Subcommand keyword `clear`.
pub(crate) const SUB_CLEAR: &str = "clear";

/// Subcommand keyword `json`.
pub(crate) const SUB_JSON: &str = "json";

/// Subcommand keyword `markdown`.
pub(crate) const SUB_MARKDOWN: &str = "markdown";

/// Confirmation flag keyword `--confirm`.
pub(crate) const FLAG_CONFIRM: &str = "--confirm";

/// Confirmation keyword `confirm`.
pub(crate) const WORD_CONFIRM: &str = "confirm";

/// Prefix selecting a remote host model via `/model remote:<profile_id>`.
pub(crate) const PREFIX_REMOTE_MODEL: &str = "remote:";

/// Prefix matching pairing URIs passed to `/connect`.
pub(crate) const PREFIX_EUV_AGENT_URI: &str = "euv-agent://";

/// Legacy pairing URI prefix passed to `/connect`.
pub(crate) const PREFIX_EUV_PAIR_URI: &str = "euv-pair://";

/// Export format label for Markdown output.
pub(crate) const FMT_LABEL_MARKDOWN: &str = "markdown";

/// Export format label for JSON output.
pub(crate) const FMT_LABEL_JSON: &str = "json";

/// Session catalog category label.
pub(crate) const CAT_SESSION: &str = "Session";

/// Peer interop catalog category label.
pub(crate) const CAT_PEER: &str = "Peer";

/// Modes catalog category label.
pub(crate) const CAT_MODES: &str = "Modes";

/// Usage string for `/help`.
pub(crate) const USAGE_HELP: &str = "/help";

/// Summary string for `/help`.
pub(crate) const SUMMARY_HELP: &str = "Show canonical slash commands and usage";

/// Usage string for `/threads`.
pub(crate) const USAGE_THREADS: &str = "/threads [list|switch <id>|delete <id>]";

/// Summary string for `/threads`.
pub(crate) const SUMMARY_THREADS: &str = "List, switch, or delete conversation threads";

/// Usage string for `/goal`.
pub(crate) const USAGE_GOAL: &str = "/goal <objective> | status | cancel";

/// Summary string for `/goal`.
pub(crate) const SUMMARY_GOAL: &str = "Run autonomous verify-until-complete goal mode";

/// Usage string for `/loop`.
pub(crate) const USAGE_LOOP: &str = "/loop <interval> <prompt> | status | stop";

/// Summary string for `/loop`.
pub(crate) const SUMMARY_LOOP: &str = "Schedule recurring prompt execution loop";

/// Usage string for `/revoke`.
pub(crate) const USAGE_REVOKE: &str = "/revoke [thread_id]";

/// Summary string for `/revoke`.
pub(crate) const SUMMARY_REVOKE: &str = "Revoke active ephemeral RAM model lease on remote PC";

/// Usage string for `/exit`.
pub(crate) const USAGE_EXIT: &str = "/exit";

/// Summary string for `/exit`.
pub(crate) const SUMMARY_EXIT: &str = "Exit the interactive CLI session";

/// Default local origin device identifier passed into workspace RPCs.
pub(crate) const CMD_LOCAL_ORIGIN_DEVICE: &str = "session";

/// Diagnostic returned when `/model remote:<id>` is invoked without an active connected peer.
pub(crate) const ERR_NO_ACTIVE_PEER_FOR_REMOTE_MODEL: &str =
    "No active paired remote PC; run `/connect <uri>` before selecting a remote model";

/// Diagnostic returned when `/snapshot` or `/rollback` runs in memory-only mode without a data directory.
pub(crate) const ERR_SNAPSHOT_MEMORY_ONLY: &str =
    "Snapshots require persistent storage paths (disabled in isolated memory mode)";

/// Diagnostic returned when `/host` fails because no local host is running for `/host uri`.
pub(crate) const ERR_LOCAL_HOST_NOT_RUNNING: &str =
    "Local peer bridge host is not running; start it with `/host [bind_addr] [token]`";
