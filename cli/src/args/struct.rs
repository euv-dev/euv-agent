use super::*;

/// Parsed top-level command and global configuration options for `euv-agent-cli`.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct CliArgs {
    /// Resolved top-level CLI command or subcommand.
    pub(crate) command: CliCommand,
    /// Optional explicit workspace root directory override (`-w` / `--workspace`).
    #[get(skip)]
    pub(crate) workspace: Option<PathBuf>,
    /// Optional explicit model profile identifier override (`-m` / `--model`).
    #[get(skip)]
    pub(crate) model: Option<String>,
    /// Optional explicit permission posture override (`--mode` or `--yolo`).
    #[get(skip)]
    pub(crate) permission_mode: Option<PermissionMode>,
    /// `true` when `--yolo` was specified.
    #[get(type(copy))]
    pub(crate) yolo: bool,
    /// Optional explicit conversation thread identifier (`--thread`).
    #[get(skip)]
    pub(crate) thread_id: Option<String>,
    /// `true` when `--continue` requested resuming the active persisted thread.
    #[get(type(copy))]
    pub(crate) continue_session: bool,
    /// `true` when `--new` requested creating a fresh conversation thread.
    #[get(type(copy))]
    pub(crate) new_session: bool,
    /// Optional explicit persistent configuration directory (`--config-dir`).
    #[get(skip)]
    pub(crate) config_dir: Option<PathBuf>,
    /// Active output presentation mode (`Human`, `Json`, or `StreamJson`).
    #[get(type(copy))]
    pub(crate) output_format: CliOutputFormat,
    /// `true` when `--non-interactive` forbids prompting on standard input.
    #[get(type(copy))]
    pub(crate) non_interactive: bool,
    /// `true` when `--no-color` explicitly disables ANSI color escapes.
    #[get(type(copy))]
    pub(crate) no_color: bool,
    /// `true` when `--quiet` suppresses non-essential terminal chrome.
    #[get(type(copy))]
    pub(crate) quiet: bool,
    /// `true` when `--verbose` enables extended reasoning and telemetry output.
    #[get(type(copy))]
    pub(crate) verbose: bool,
    /// `true` when `--confirm` acknowledges elevated sandbox overrides.
    #[get(type(copy))]
    pub(crate) confirm: bool,
}
