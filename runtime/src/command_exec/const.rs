/// POSIX shell binary used for native command execution on Unix platforms.
pub const POSIX_SHELL_BIN: &str = "sh";

/// POSIX shell command execution flag.
pub const POSIX_SHELL_FLAG: &str = "-c";

/// Windows command interpreter binary used on Windows hosts.
pub const WINDOWS_SHELL_BIN: &str = "cmd";

/// Windows shell command execution flag.
pub const WINDOWS_SHELL_FLAG: &str = "/C";

/// Git executable name.
pub const GIT_BIN: &str = "git";

/// Git clone subcommand argument.
pub const GIT_SUBCMD_CLONE: &str = "clone";

/// Git status subcommand argument.
pub const GIT_SUBCMD_STATUS: &str = "status";

/// Git log subcommand argument.
pub const GIT_SUBCMD_LOG: &str = "log";

/// Git diff subcommand argument.
pub const GIT_SUBCMD_DIFF: &str = "diff";

/// Git branch subcommand argument.
pub const GIT_SUBCMD_BRANCH: &str = "branch";

/// Git show subcommand argument.
pub const GIT_SUBCMD_SHOW: &str = "show";

/// Git rev-parse subcommand argument.
pub const GIT_SUBCMD_REV_PARSE: &str = "rev-parse";

/// Git suffix stripped when deriving default clone target folder names.
pub const GIT_URL_SUFFIX: &str = ".git";

/// Read-only shell command prefixes that remain permitted in `PlanReadOnly` and `AcceptEdits` modes.
pub const READ_ONLY_SHELL_PREFIXES: [&str; 12] = [
    "ls", "pwd", "cat", "head", "tail", "echo", "which", "wc", "find", "rg", "grep", "uname",
];

/// Error emitted when a native process command is invoked on a `wasm32` build without a connected remote peer.
pub const ERR_WASM_REQUIRES_REMOTE_PEER: &str =
    "local process execution requires a native host or connected PC/Mobile peer";

/// Error emitted when an empty command or clone URL is supplied.
pub const ERR_EMPTY_COMMAND_INPUT: &str = "command or repository URL cannot be empty";

/// Error emitted when shell control metacharacters violate read-only classification.
pub const SHELL_MUTATING_OPERATORS: [&str; 6] = [">", ">>", "|", "&&", ";", "`"];

/// Default wall-clock execution timeout in seconds for shell and harness commands to prevent permanent hangs.
#[cfg(not(target_arch = "wasm32"))]
pub const DEFAULT_SHELL_COMMAND_TIMEOUT_SECS: u64 = 120;

/// Exit code reported when a shell command exceeds its wall-clock timeout and is terminated.
#[cfg(not(target_arch = "wasm32"))]
pub const SHELL_COMMAND_TIMEOUT_EXIT_CODE: i32 = 124;

/// Polling cadence in milliseconds while waiting on a bounded shell command child process.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SHELL_COMMAND_POLL_INTERVAL_MS: u64 = 25;

/// Maximum captured stdout/stderr byte count per stream so runaway commands cannot exhaust RAM.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const MAX_SHELL_CAPTURE_BYTES: usize = 2 * 1024 * 1024;

/// Unix `pkill` executable used to reap descendant child processes on command timeout.
#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const UNIX_PKILL_BIN: &str = "pkill";
