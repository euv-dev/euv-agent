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
pub(crate) fn classify_shell_operation(command: &str) -> OperationCategory {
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
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn build_harness_invocation(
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
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn derive_clone_folder_name(url: &str) -> String {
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

/// Executes a shell or mainstream agent harness command inside `cwd` under `sandbox` with a hard wall-clock `timeout_dur`.
///
/// # Arguments
///
/// - `&SandboxEngine` - Enforcing sandbox engine (never bypassed by `PermissionMode::Yolo`).
/// - `&Path` - Working directory for the spawned process.
/// - `&str` - Raw command or prompt text.
/// - `AgentHarnessKind` - Target harness (`Native` runs platform shell; others invoke CLI binary with permission flags).
/// - `PermissionMode` - Active permission mode translated into CLI flags for non-native harnesses.
/// - `Duration` - Maximum wall-clock execution budget before terminating the child process group.
///
/// # Returns
///
/// - `Result<CommandExecutionOutcome, String>` - Execution telemetry or fail-closed sandbox/spawn error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_shell_command_with_sandbox(
    sandbox: &SandboxEngine,
    cwd: &Path,
    command: &str,
    harness: AgentHarnessKind,
    mode: PermissionMode,
    timeout_dur: Duration,
) -> Result<CommandExecutionOutcome, String> {
    let trimmed: &str = command.trim();
    if trimmed.is_empty() {
        return Err(ERR_EMPTY_COMMAND_INPUT.to_string());
    }
    let mut req: SandboxCommandRequest = if harness == AgentHarnessKind::Native {
        SandboxCommandRequest::shell(trimmed.to_string())
    } else {
        let (program, args): (String, Vec<String>) =
            build_harness_invocation(harness, mode, trimmed);
        SandboxCommandRequest::program(program, args)
    };
    let safe_timeout: Duration = timeout_dur.max(Duration::from_millis(50));
    let _: &mut SandboxCommandRequest = req
        .set_cwd(Some(cwd.to_path_buf()))
        .set_timeout_override_ms(Some(safe_timeout.as_millis() as u64));
    let out: SandboxCommandOutput =
        sandbox
            .execute_blocking(&req)
            .map_err(|deny: SandboxDecision| {
                format!(
                    "sandbox denied ({}): {}",
                    deny.get_rule(),
                    deny.get_reason()
                )
            })?;
    let mut stderr_str: String = out.get_stderr().clone();
    if out.get_timed_out() {
        let note: String = format!(
            "Command timed out after {}ms and was terminated.",
            safe_timeout.as_millis()
        );
        if stderr_str.trim().is_empty() {
            stderr_str = note;
        } else {
            stderr_str.push('\n');
            stderr_str.push_str(&note);
        }
    }
    Ok(CommandExecutionOutcome::new(
        trimmed.to_string(),
        cwd.to_string_lossy().to_string(),
        out.get_exit_code(),
        out.get_stdout().clone(),
        stderr_str,
        out.get_elapsed_ms(),
        PermissionVerdict::Allow,
    ))
}

/// Executes a shell or mainstream agent harness command inside `cwd` under `sandbox` with the default timeout budget.
///
/// # Arguments
///
/// - `&SandboxEngine` - Enforcing sandbox engine.
/// - `&Path` - Working directory for the spawned process.
/// - `&str` - Raw command or prompt text.
/// - `AgentHarnessKind` - Target harness.
/// - `PermissionMode` - Active permission mode translated into CLI flags.
///
/// # Returns
///
/// - `Result<CommandExecutionOutcome, String>` - Execution telemetry or spawn/sandbox error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_shell_command_sandboxed(
    sandbox: &SandboxEngine,
    cwd: &Path,
    command: &str,
    harness: AgentHarnessKind,
    mode: PermissionMode,
) -> Result<CommandExecutionOutcome, String> {
    execute_shell_command_with_sandbox(
        sandbox,
        cwd,
        command,
        harness,
        mode,
        Duration::from_secs(DEFAULT_SHELL_COMMAND_TIMEOUT_SECS),
    )
}

/// WebAssembly fallback for sandboxed shell execution, instructing the caller to route through a paired native peer.
///
/// # Arguments
///
/// - `&SandboxEngine` - Unused sandbox engine on WebAssembly.
/// - `&Path` - Unused working directory path on WebAssembly.
/// - `&str` - Requested command text.
/// - `AgentHarnessKind` - Target harness.
/// - `PermissionMode` - Active permission mode.
///
/// # Returns
///
/// - `Result<CommandExecutionOutcome, String>` - Informative error directing execution to a connected peer.
#[cfg(target_arch = "wasm32")]
pub(crate) fn execute_shell_command_sandboxed(
    _sandbox: &SandboxEngine,
    _cwd: &Path,
    _command: &str,
    _harness: AgentHarnessKind,
    _mode: PermissionMode,
) -> Result<CommandExecutionOutcome, String> {
    Err(ERR_WASM_REQUIRES_REMOTE_PEER.to_string())
}

/// Validates a `git clone` source URL against flag injection, disallowed remote helpers, `file://`/local path escapes, and network policy.
///
/// # Arguments
///
/// - `&SandboxEngine` - Enforcing sandbox engine.
/// - `&str` - Trimmed repository URL or local path.
///
/// # Returns
///
/// - `Result<String, String>` - Safe normalized source argument passed after `--` to `git clone`.
#[cfg(not(target_arch = "wasm32"))]
fn validate_git_clone_source(sandbox: &SandboxEngine, trimmed_url: &str) -> Result<String, String> {
    if trimmed_url.is_empty() || trimmed_url.contains('\0') || trimmed_url.starts_with('-') {
        return Err(ERR_GIT_CLONE_INVALID_URL.to_string());
    }
    let lower: String = trimmed_url.to_ascii_lowercase();
    if lower.starts_with(GIT_EXT_SCHEME_PREFIX) {
        return Err(ERR_GIT_CLONE_INVALID_URL.to_string());
    }
    if lower.starts_with(GIT_FILE_SCHEME_PREFIX) {
        let rest: &str = &trimmed_url[GIT_FILE_SCHEME_PREFIX.len()..];
        let localhost_len: usize = GIT_FILE_LOCALHOST.len();
        let local_str: &str = if rest.starts_with('/') {
            rest
        } else if rest
            .as_bytes()
            .get(..localhost_len)
            .is_some_and(|host: &[u8]| host.eq_ignore_ascii_case(GIT_FILE_LOCALHOST.as_bytes()))
            && rest.as_bytes().get(localhost_len) == Some(&b'/')
        {
            &rest[localhost_len..]
        } else {
            return Err(ERR_GIT_CLONE_INVALID_URL.to_string());
        };
        let decision: SandboxDecision =
            sandbox.check_path(Path::new(local_str), SandboxAccessKind::Read);
        if !decision.is_allowed() {
            return Err(format!(
                "sandbox denied ({}): {}",
                decision.get_rule(),
                decision.get_reason()
            ));
        }
        return Ok(decision
            .try_get_resolved_path()
            .map(|p: &Path| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| local_str.to_string()));
    }
    if let Some(host) = extract_url_host(trimmed_url) {
        let network: SandboxNetworkPolicy = sandbox.policy().effective_network();
        if !network.allows_host(&host) {
            return Err(ERR_GIT_CLONE_NETWORK_DENIED.to_string());
        }
        return Ok(trimmed_url.to_string());
    }
    if trimmed_url.contains("://") {
        return Err(ERR_GIT_CLONE_INVALID_URL.to_string());
    }
    let is_win_drive: bool = trimmed_url.len() >= 2
        && trimmed_url.as_bytes()[0].is_ascii_alphabetic()
        && trimmed_url.as_bytes()[1] == b':';
    if !is_win_drive
        && let Some((lhs, _)) = trimmed_url.split_once(':')
        && !lhs.contains('/')
        && !lhs.contains('\\')
    {
        if lhs.is_empty() || trimmed_url.contains("::") {
            return Err(ERR_GIT_CLONE_INVALID_URL.to_string());
        }
        let host: &str = lhs.rsplit('@').next().unwrap_or("");
        let network: SandboxNetworkPolicy = sandbox.policy().effective_network();
        if !network.allows_host(host) {
            return Err(ERR_GIT_CLONE_NETWORK_DENIED.to_string());
        }
        return Ok(trimmed_url.to_string());
    }
    let decision: SandboxDecision =
        sandbox.check_path(Path::new(trimmed_url), SandboxAccessKind::Read);
    if !decision.is_allowed() {
        return Err(format!(
            "sandbox denied ({}): {}",
            decision.get_rule(),
            decision.get_reason()
        ));
    }
    Ok(trimmed_url.to_string())
}

/// Pre-evaluates sandbox network and path policies for a `git clone` request, returning a structured [`SandboxDecision`] when blocked by an escalatable or fail-closed sandbox rule.
///
/// # Arguments
///
/// - `&SandboxEngine` - Enforcing sandbox engine.
/// - `&Path` - Workspace root directory.
/// - `&str` - Repository URL or local bare path.
/// - `Option<&str>` - Optional target directory name or path.
///
/// # Returns
///
/// - `Result<(), SandboxDecision>` - `Ok(())` when sandbox policies allow cloning, or the blocking [`SandboxDecision`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn check_git_clone_sandbox_decision(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    url: &str,
    target_dir: Option<&str>,
) -> Result<(), SandboxDecision> {
    let backend: SandboxBackend = sandbox.capabilities().get_backend();
    let trimmed_url: &str = url.trim();
    if trimmed_url.is_empty() {
        return Err(SandboxDecision::deny(
            backend,
            SB_RULE_EMPTY_CMD,
            ERR_EMPTY_COMMAND_INPUT.to_string(),
        ));
    }
    if trimmed_url.contains('\0') || trimmed_url.starts_with('-') {
        return Err(SandboxDecision::deny(
            backend,
            SB_RULE_INVALID_PATH,
            ERR_GIT_CLONE_INVALID_URL.to_string(),
        ));
    }
    let lower: String = trimmed_url.to_ascii_lowercase();
    if lower.starts_with(GIT_EXT_SCHEME_PREFIX) {
        return Err(SandboxDecision::deny(
            backend,
            SB_RULE_INVALID_PATH,
            ERR_GIT_CLONE_INVALID_URL.to_string(),
        ));
    }
    let network: SandboxNetworkPolicy = sandbox.policy().effective_network();
    if lower.starts_with(GIT_FILE_SCHEME_PREFIX) {
        let rest: &str = &trimmed_url[GIT_FILE_SCHEME_PREFIX.len()..];
        let localhost_len: usize = GIT_FILE_LOCALHOST.len();
        let local_str: &str = if rest.starts_with('/') {
            rest
        } else if rest
            .as_bytes()
            .get(..localhost_len)
            .is_some_and(|host: &[u8]| host.eq_ignore_ascii_case(GIT_FILE_LOCALHOST.as_bytes()))
            && rest.as_bytes().get(localhost_len) == Some(&b'/')
        {
            &rest[localhost_len..]
        } else {
            return Err(SandboxDecision::deny(
                backend,
                SB_RULE_INVALID_PATH,
                ERR_GIT_CLONE_INVALID_URL.to_string(),
            ));
        };
        let dec: SandboxDecision =
            sandbox.check_path(Path::new(local_str), SandboxAccessKind::Read);
        if !dec.is_allowed() {
            return Err(dec);
        }
    } else if let Some(host) = extract_url_host(trimmed_url) {
        if !network.allows_host(&host) {
            let rule: &str = if matches!(network, SandboxNetworkPolicy::DenyAll) {
                SB_RULE_NETWORK_DENIED
            } else {
                SB_RULE_HOST_NOT_ALLOWED
            };
            return Err(SandboxDecision::deny(
                backend,
                rule,
                ERR_GIT_CLONE_NETWORK_DENIED.to_string(),
            ));
        }
    } else if trimmed_url.contains("://") {
        return Err(SandboxDecision::deny(
            backend,
            SB_RULE_INVALID_PATH,
            ERR_GIT_CLONE_INVALID_URL.to_string(),
        ));
    } else {
        let is_win_drive: bool = trimmed_url.len() >= 2
            && trimmed_url.as_bytes()[0].is_ascii_alphabetic()
            && trimmed_url.as_bytes()[1] == b':';
        if !is_win_drive
            && let Some((lhs, _)) = trimmed_url.split_once(':')
            && !lhs.contains('/')
            && !lhs.contains('\\')
        {
            if lhs.is_empty() || trimmed_url.contains("::") {
                return Err(SandboxDecision::deny(
                    backend,
                    SB_RULE_INVALID_PATH,
                    ERR_GIT_CLONE_INVALID_URL.to_string(),
                ));
            }
            let host: &str = lhs.rsplit('@').next().unwrap_or("");
            if !network.allows_host(host) {
                let rule: &str = if matches!(network, SandboxNetworkPolicy::DenyAll) {
                    SB_RULE_NETWORK_DENIED
                } else {
                    SB_RULE_HOST_NOT_ALLOWED
                };
                return Err(SandboxDecision::deny(
                    backend,
                    rule,
                    ERR_GIT_CLONE_NETWORK_DENIED.to_string(),
                ));
            }
        } else {
            let dec: SandboxDecision =
                sandbox.check_path(Path::new(trimmed_url), SandboxAccessKind::Read);
            if !dec.is_allowed() {
                return Err(dec);
            }
        }
    }
    let folder_rel: String = target_dir
        .map(|val: &str| val.trim().to_string())
        .filter(|val: &String| !val.is_empty())
        .unwrap_or_else(|| derive_clone_folder_name(trimmed_url));
    let canon_root: PathBuf = canonicalize_with_leaf(workspace_root, Path::new(""))
        .map_err(|err: String| SandboxDecision::deny(backend, SB_RULE_INVALID_PATH, err))?;
    let canon_dest: PathBuf = canonicalize_with_leaf(&canon_root, Path::new(&folder_rel))
        .map_err(|err: String| SandboxDecision::deny(backend, SB_RULE_INVALID_PATH, err))?;
    let dst_dec: SandboxDecision = sandbox.check_path(&canon_dest, SandboxAccessKind::Write);
    if !dst_dec.is_allowed() {
        return Err(dst_dec);
    }
    Ok(())
}

/// WebAssembly stub for `check_git_clone_sandbox_decision`.
///
/// # Arguments
///
/// - `&SandboxEngine` - Unused sandbox engine on WebAssembly.
/// - `&Path` - Unused workspace root on WebAssembly.
/// - `&str` - Unused repository URL on WebAssembly.
/// - `Option<&str>` - Unused destination directory on WebAssembly.
///
/// # Returns
///
/// - `Result<(), SandboxDecision>` - Always returns `Ok(())` on WebAssembly so execution falls through to the peer-forwarding error.
#[cfg(target_arch = "wasm32")]
pub(crate) fn check_git_clone_sandbox_decision(
    _sandbox: &SandboxEngine,
    _workspace_root: &Path,
    _url: &str,
    _target_dir: Option<&str>,
) -> Result<(), SandboxDecision> {
    Ok(())
}

/// Clones a Git repository safely into `workspace_root` under `sandbox`, blocking flag injection, unauthorized `file://`/local sources, and disallowed network hosts.
///
/// # Arguments
///
/// - `&SandboxEngine` - Enforcing sandbox engine.
/// - `&Path` - Workspace root directory.
/// - `&str` - Repository URL or local bare repository path.
/// - `Option<&str>` - Optional workspace-relative target folder name.
///
/// # Returns
///
/// - `Result<CommandExecutionOutcome, String>` - Git clone stdout/stderr/exit status or safety error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_git_clone_with_sandbox(
    sandbox: &SandboxEngine,
    workspace_root: &Path,
    url: &str,
    target_dir: Option<&str>,
) -> Result<CommandExecutionOutcome, String> {
    let trimmed_url: &str = url.trim();
    if trimmed_url.is_empty() {
        return Err(ERR_EMPTY_COMMAND_INPUT.to_string());
    }
    let safe_source: String = validate_git_clone_source(sandbox, trimmed_url)?;
    let folder_rel: String = target_dir
        .map(|val: &str| val.trim().to_string())
        .filter(|val: &String| !val.is_empty())
        .unwrap_or_else(|| derive_clone_folder_name(trimmed_url));
    let destination: PathBuf = resolve_sandboxed_path(
        sandbox,
        workspace_root,
        &folder_rel,
        SandboxAccessKind::Write,
        false,
    )?;
    let dest_str: String = destination.to_string_lossy().into_owned();
    let mut req: SandboxCommandRequest = SandboxCommandRequest::program(
        GIT_BIN.to_string(),
        vec![
            GIT_SUBCMD_CLONE.to_string(),
            "--".to_string(),
            safe_source,
            dest_str,
        ],
    );
    let _: &mut SandboxCommandRequest = req
        .set_cwd(Some(workspace_root.to_path_buf()))
        .set_timeout_override_ms(Some(DEFAULT_SHELL_COMMAND_TIMEOUT_SECS * 1000));
    let out: SandboxCommandOutput =
        sandbox
            .execute_blocking(&req)
            .map_err(|deny: SandboxDecision| {
                format!(
                    "sandbox denied ({}): {}",
                    deny.get_rule(),
                    deny.get_reason()
                )
            })?;
    Ok(CommandExecutionOutcome::new(
        format!("{GIT_BIN} {GIT_SUBCMD_CLONE} {trimmed_url} {folder_rel}"),
        workspace_root.to_string_lossy().to_string(),
        out.get_exit_code(),
        out.get_stdout().clone(),
        out.get_stderr().clone(),
        out.get_elapsed_ms(),
        PermissionVerdict::Allow,
    ))
}

/// WebAssembly fallback for sandboxed `git clone`, instructing the caller to route through a paired native peer.
///
/// # Arguments
///
/// - `&SandboxEngine` - Unused sandbox engine on WebAssembly.
/// - `&Path` - Unused workspace root on WebAssembly.
/// - `&str` - Repository URL.
/// - `Option<&str>` - Optional destination folder name.
///
/// # Returns
///
/// - `Result<CommandExecutionOutcome, String>` - Informative peer-forwarding error.
#[cfg(target_arch = "wasm32")]
pub(crate) fn execute_git_clone_with_sandbox(
    _sandbox: &SandboxEngine,
    _workspace_root: &Path,
    _url: &str,
    _target_dir: Option<&str>,
) -> Result<CommandExecutionOutcome, String> {
    Err(ERR_WASM_REQUIRES_REMOTE_PEER.to_string())
}
