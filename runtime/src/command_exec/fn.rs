use super::*;

/// Classifies a raw shell command string into the appropriate [`OperationCategory`] for permission evaluation.
///
/// # Arguments
///
/// - `&str` - Raw shell command line.
///
/// # Returns
///
/// - `OperationCategory` - Classified permission category (`GitClone`, `GitRead`, `GitWrite`, `ShellReadOnly`, or `ShellMutating`).
#[must_use]
pub fn classify_shell_operation(command: &str) -> OperationCategory {
    let trimmed: &str = command.trim();
    if trimmed.is_empty() {
        return OperationCategory::ShellReadOnly;
    }
    if SHELL_MUTATING_OPERATORS
        .iter()
        .any(|op: &&str| trimmed.contains(op))
    {
        return OperationCategory::ShellMutating;
    }
    let mut parts: SplitWhitespace<'_> = trimmed.split_whitespace();
    let head: &str = parts.next().unwrap_or("");
    if head == GIT_BIN {
        let sub: &str = parts.next().unwrap_or("");
        if sub == GIT_SUBCMD_CLONE {
            return OperationCategory::GitClone;
        }
        if sub == GIT_SUBCMD_STATUS
            || sub == GIT_SUBCMD_LOG
            || sub == GIT_SUBCMD_DIFF
            || sub == GIT_SUBCMD_SHOW
            || sub == GIT_SUBCMD_REV_PARSE
            || (sub == GIT_SUBCMD_BRANCH && parts.next().is_none())
        {
            return OperationCategory::GitRead;
        }
        return OperationCategory::GitWrite;
    }
    if READ_ONLY_SHELL_PREFIXES.contains(&head) {
        return OperationCategory::ShellReadOnly;
    }
    OperationCategory::ShellMutating
}

/// Builds the exact executable program and argument vector for `harness` and `mode` (including mainstream YOLO flags).
///
/// # Arguments
///
/// - `AgentHarnessKind` - Target CLI harness (`Native`, `ClaudeCode`, `Codex`, `GeminiCli`, `Antigravity`, or `OpenCode`).
/// - `PermissionMode` - Active execution approval posture.
/// - `&str` - Shell command or agent prompt string.
///
/// # Returns
///
/// - `(String, Vec<String>)` - Executable binary name and ordered argument list.
#[must_use]
pub fn build_harness_invocation(
    harness: AgentHarnessKind,
    mode: PermissionMode,
    command: &str,
) -> (String, Vec<String>) {
    match harness {
        AgentHarnessKind::Native => {
            if cfg!(windows) {
                (
                    WINDOWS_SHELL_BIN.to_string(),
                    vec![WINDOWS_SHELL_FLAG.to_string(), command.to_string()],
                )
            } else {
                (
                    POSIX_SHELL_BIN.to_string(),
                    vec![POSIX_SHELL_FLAG.to_string(), command.to_string()],
                )
            }
        }
        _ => {
            let mut args: Vec<String> = mode.to_cli_flags(harness);
            args.push(command.to_string());
            (harness.binary_name().to_string(), args)
        }
    }
}

/// Derives a safe workspace-relative folder name from a Git repository URL when no explicit `target_dir` is provided.
///
/// # Arguments
///
/// - `&str` - Repository URL or filesystem path.
///
/// # Returns
///
/// - `String` - Clean directory name inside the workspace root.
#[must_use]
pub fn derive_clone_folder_name(url: &str) -> String {
    let trimmed: &str = url.trim().trim_end_matches(['/', '\\']);
    let last_seg: &str = trimmed.rsplit(['/', '\\', ':']).next().unwrap_or("");
    let stripped: &str = last_seg.strip_suffix(GIT_URL_SUFFIX).unwrap_or(last_seg);
    let clean: String = stripped
        .chars()
        .filter(|ch: &char| ch.is_ascii_alphanumeric() || *ch == '-' || *ch == '_' || *ch == '.')
        .collect();
    if clean.is_empty() || clean == "." || clean == ".." {
        DEFAULT_WORKSPACE_LABEL.to_string()
    } else {
        clean
    }
}

/// Executes a shell or mainstream agent harness command inside `cwd`, capturing stdout, stderr, exit code, and timing.
///
/// # Arguments
///
/// - `&Path` - Working directory for the spawned process.
/// - `&str` - Raw command or prompt text.
/// - `AgentHarnessKind` - Target harness (`Native` runs platform shell; others invoke CLI binary with permission flags).
/// - `PermissionMode` - Active permission mode translated into CLI flags.
///
/// # Returns
///
/// - `Result<CommandExecutionOutcome, String>` - Execution telemetry or spawn error.
#[cfg(not(target_arch = "wasm32"))]
pub fn execute_shell_command(
    cwd: &Path,
    command: &str,
    harness: AgentHarnessKind,
    mode: PermissionMode,
) -> Result<CommandExecutionOutcome, String> {
    let trimmed: &str = command.trim();
    if trimmed.is_empty() {
        return Err(ERR_EMPTY_COMMAND_INPUT.to_string());
    }
    let (program, args): (String, Vec<String>) = build_harness_invocation(harness, mode, trimmed);
    let started: Instant = Instant::now();
    let output: Output = Command::new(&program)
        .args(&args)
        .current_dir(cwd)
        .output()
        .map_err(|err: io::Error| format!("failed to spawn `{program}`: {err}"))?;
    let elapsed_ms: u64 = started.elapsed().as_millis() as u64;
    let exit_code: i32 = output.status.code().unwrap_or(-1);
    let stdout_str: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr_str: String = String::from_utf8_lossy(&output.stderr).to_string();
    Ok(CommandExecutionOutcome::new(
        trimmed.to_string(),
        cwd.to_string_lossy().to_string(),
        exit_code,
        stdout_str,
        stderr_str,
        elapsed_ms,
        PermissionVerdict::Allow,
    ))
}

/// WebAssembly fallback returning a clear peer-forwarding notice when local OS process execution is unavailable.
///
/// # Arguments
///
/// - `&Path` - Unused working directory path on WebAssembly.
/// - `&str` - Requested command text.
/// - `AgentHarnessKind` - Target harness.
/// - `PermissionMode` - Active permission mode.
///
/// # Returns
///
/// - `Result<CommandExecutionOutcome, String>` - Always returns an informative error directing execution to a connected peer.
#[cfg(target_arch = "wasm32")]
pub fn execute_shell_command(
    _cwd: &Path,
    _command: &str,
    _harness: AgentHarnessKind,
    _mode: PermissionMode,
) -> Result<CommandExecutionOutcome, String> {
    Err(ERR_WASM_REQUIRES_REMOTE_PEER.to_string())
}

/// Clones a Git repository safely into `workspace_root` using native `git clone`.
///
/// # Arguments
///
/// - `&Path` - Workspace root directory.
/// - `&str` - Repository URL or local bare repository path.
/// - `Option<&str>` - Optional workspace-relative target folder name.
///
/// # Returns
///
/// - `Result<CommandExecutionOutcome, String>` - Git clone stdout/stderr/exit status or safety error.
#[cfg(not(target_arch = "wasm32"))]
pub fn execute_git_clone(
    workspace_root: &Path,
    url: &str,
    target_dir: Option<&str>,
) -> Result<CommandExecutionOutcome, String> {
    let trimmed_url: &str = url.trim();
    if trimmed_url.is_empty() {
        return Err(ERR_EMPTY_COMMAND_INPUT.to_string());
    }
    let folder_rel: String = target_dir
        .map(|val: &str| val.trim().to_string())
        .filter(|val: &String| !val.is_empty())
        .unwrap_or_else(|| derive_clone_folder_name(trimmed_url));
    let destination: PathBuf = resolve_workspace_path(workspace_root, &folder_rel)?;
    let started: Instant = Instant::now();
    let output: Output = Command::new(GIT_BIN)
        .arg(GIT_SUBCMD_CLONE)
        .arg(trimmed_url)
        .arg(&destination)
        .current_dir(workspace_root)
        .output()
        .map_err(|err: io::Error| format!("git clone spawn error: {err}"))?;
    let elapsed_ms: u64 = started.elapsed().as_millis() as u64;
    let exit_code: i32 = output.status.code().unwrap_or(-1);
    let stdout_str: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr_str: String = String::from_utf8_lossy(&output.stderr).to_string();
    Ok(CommandExecutionOutcome::new(
        format!("{GIT_BIN} {GIT_SUBCMD_CLONE} {trimmed_url} {folder_rel}"),
        workspace_root.to_string_lossy().to_string(),
        exit_code,
        stdout_str,
        stderr_str,
        elapsed_ms,
        PermissionVerdict::Allow,
    ))
}

/// WebAssembly fallback for `git clone`, instructing the caller to route through a paired native peer.
///
/// # Arguments
///
/// - `&Path` - Unused workspace root on WebAssembly.
/// - `&str` - Repository URL.
/// - `Option<&str>` - Optional destination folder name.
///
/// # Returns
///
/// - `Result<CommandExecutionOutcome, String>` - Informative peer-forwarding error.
#[cfg(target_arch = "wasm32")]
pub fn execute_git_clone(
    _workspace_root: &Path,
    _url: &str,
    _target_dir: Option<&str>,
) -> Result<CommandExecutionOutcome, String> {
    Err(ERR_WASM_REQUIRES_REMOTE_PEER.to_string())
}
