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

/// URL scheme prefix identifying local `file://` Git clone sources.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GIT_FILE_SCHEME_PREFIX: &str = "file://";

/// Git remote helper prefix blocked during `git clone` to prevent arbitrary command execution.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GIT_EXT_SCHEME_PREFIX: &str = "ext::";

/// Localhost hostname accepted in `file://localhost/...` Git clone URLs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GIT_FILE_LOCALHOST: &str = "localhost";

/// Error emitted when a `git clone` URL begins with `-` (option injection such as `--upload-pack`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_GIT_CLONE_INVALID_URL: &str = "git clone URL is rejected by sandbox validation (flag injection, NUL byte, or unsupported scheme)";

/// Error emitted when a remote `git clone` URL violates the active sandbox network policy.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_GIT_CLONE_NETWORK_DENIED: &str =
    "git clone remote host is blocked by active sandbox network policy";
