pub(crate) const TERMINAL_NAME: &str = "Terminal & Logs";

pub(crate) const TERMINAL_DESC: &str = "Command execution console, permission-gated shell runner, repository cloning, and virtualized logs.";

pub(crate) const TERMINAL_ICON: &str = "terminal";

pub(crate) const TERMINAL_VIEW_TITLE: &str = "Terminal";

pub(crate) const CMD_RUN: &str = "/run";

pub(crate) const CMD_RUN_USAGE: &str = "/run <command>";

pub(crate) const CMD_RUN_DESC: &str = "Run a permission-gated shell command in the workspace.";

pub(crate) const CMD_CLONE: &str = "/clone";

pub(crate) const CMD_CLONE_USAGE: &str = "/clone <git_url> [dir]";

pub(crate) const CMD_CLONE_DESC: &str = "Clone a Git repository into the active workspace.";

pub(crate) const CMD_EXEC: &str = "/exec";

pub(crate) const CMD_EXEC_USAGE: &str = "/exec <command>";

pub(crate) const CMD_EXEC_DESC: &str = "Execute a shell command through the permission runner.";

pub(crate) const CMD_GIT: &str = "/git";

pub(crate) const CMD_GIT_USAGE: &str = "/git <subcommand>";

pub(crate) const CMD_GIT_DESC: &str = "Run a git command against the active workspace repository.";

pub(crate) const TOOL_RUN_COMMAND: &str = "run_command";

pub(crate) const TOOL_RUN_COMMAND_DESC: &str =
    "Execute a workspace shell command under the active permission policy.";

pub(crate) const SCHEMA_RUN_COMMAND: &str =
    r#"{"type":"object","properties":{"command":{"type":"string"}},"required":["command"]}"#;

pub(crate) const CALLOUT_TERMINAL_TITLE: &str = "Terminal Console";

pub(crate) const JSON_KEY_COMMAND: &str = "command";

pub(crate) const DEFAULT_GIT_SUBCMD: &str = "status";
