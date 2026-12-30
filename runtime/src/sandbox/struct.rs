use super::*;

/// Resource ceilings enforced on each sandboxed command execution (`0` disables optional rlimits).
#[derive(Clone, Copy, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SandboxResourceLimits {
    /// Maximum wall-clock execution time in milliseconds before the process tree is terminated.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) timeout_ms: u64,
    /// Maximum retained stdout byte length after safe UTF-8 boundary truncation.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) max_stdout_bytes: usize,
    /// Maximum retained stderr byte length after safe UTF-8 boundary truncation.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) max_stderr_bytes: usize,
    /// Maximum address-space memory in MiB (`0` omits the rlimit).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) max_memory_mb: u64,
    /// Maximum CPU time in seconds (`0` omits the rlimit).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) max_cpu_secs: u64,
    /// Maximum open file descriptors (`0` omits the rlimit).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) max_open_files: u64,
    /// Maximum child processes/threads (`0` omits the rlimit).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) max_procs: u64,
}

/// Complete layered policy defining path, command, network, environment, and resource restrictions.
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SandboxPolicy {
    /// Active confinement posture (defaults to [`SandboxMode::WorkspaceWrite`]).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) mode: SandboxMode,
    /// Explicit acknowledgement required before [`SandboxMode::FullAccess`] is honored.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) full_access_confirmed: bool,
    /// Explicit override required before [`SandboxMode::Disabled`] is honored.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) disabled_override: bool,
    /// When `true`, command execution fails closed unless an OS-enforced backend is active.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) require_os_isolation: bool,
    /// When `true`, default sensitive credential paths and dotfiles remain strictly denied.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) enforce_sensitive_defaults: bool,
    /// Primary workspace root directory confined for reads (and writes in `WorkspaceWrite`).
    #[serde(default)]
    pub(crate) workspace_root: PathBuf,
    /// Additional roots permitted for read access outside the workspace.
    #[serde(default)]
    pub(crate) allowed_read_paths: Vec<PathBuf>,
    /// Additional roots permitted for write access outside the workspace.
    #[serde(default)]
    pub(crate) allowed_write_paths: Vec<PathBuf>,
    /// Explicit paths always denied even when nested inside the workspace or an allowed root.
    #[serde(default)]
    pub(crate) denied_paths: Vec<PathBuf>,
    /// Optional command allowlist (mandatory and non-empty in [`SandboxMode::Restricted`]).
    #[serde(default)]
    pub(crate) allowed_commands: Vec<String>,
    /// Command basenames explicitly denied across non-disabled modes.
    #[serde(default)]
    pub(crate) denied_commands: Vec<String>,
    /// Extra case-insensitive command-line substrings rejected across non-disabled modes.
    #[serde(default)]
    pub(crate) denied_patterns: Vec<String>,
    /// Outbound network egress policy.
    #[serde(default)]
    pub(crate) network: SandboxNetworkPolicy,
    /// Host environment variable names permitted to flow into the sandboxed process.
    #[serde(default)]
    pub(crate) allowed_env_vars: Vec<String>,
    /// Uppercased suffixes whose matching environment variables are scrubbed unconditionally.
    #[serde(default)]
    pub(crate) secret_env_suffixes: Vec<String>,
    /// Explicit non-secret environment variables injected into every sandboxed process.
    #[serde(default)]
    pub(crate) extra_env: BTreeMap<String, String>,
    /// Resource limits enforced on command execution.
    #[serde(default)]
    pub(crate) limits: SandboxResourceLimits,
    /// Maximum number of recent audit entries retained in the ring buffer.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) audit_capacity: usize,
}

/// Detected host sandbox backend capabilities and honest isolation level.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct SandboxCapabilities {
    /// Normalized host platform identifier (`macos`, `linux`, `windows`, `android`, `ios`, `wasm32`).
    #[serde(default)]
    pub(crate) platform: String,
    /// Selected default sandbox backend for this host.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) backend: SandboxBackend,
    /// Strongest isolation boundary genuinely enforced by `backend`.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) isolation_level: SandboxIsolationLevel,
    /// Whether the backend permits spawning local subprocesses.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) supports_local_exec: bool,
    /// Whether the backend enforces OS-level filesystem write isolation.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) supports_filesystem_isolation: bool,
    /// Whether the backend enforces OS-level network namespace or profile isolation.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) supports_network_isolation: bool,
    /// Whether the backend applies process-level resource limits (memory/CPU/files/procs).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) supports_rlimits: bool,
    /// Whether macOS `/usr/bin/sandbox-exec` was detected.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) has_seatbelt: bool,
    /// Whether Linux `bwrap` was detected.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) has_bwrap: bool,
    /// Whether Linux `unshare` was detected.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) has_unshare: bool,
    /// Whether Linux `prlimit` was detected.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) has_prlimit: bool,
    /// Resolved executable path of the primary selected backend wrapper binary, if any.
    #[get(skip)]
    #[serde(default)]
    pub(crate) backend_binary: Option<PathBuf>,
    /// Resolved `bwrap` executable path when detected.
    #[get(skip)]
    #[serde(default)]
    pub(crate) bwrap_binary: Option<PathBuf>,
    /// Resolved `unshare` executable path when detected.
    #[get(skip)]
    #[serde(default)]
    pub(crate) unshare_binary: Option<PathBuf>,
    /// Resolved `prlimit` executable path when detected.
    #[get(skip)]
    #[serde(default)]
    pub(crate) prlimit_binary: Option<PathBuf>,
    /// Human-readable probe diagnostics describing active capabilities and gaps.
    #[serde(default)]
    pub(crate) notes: Vec<String>,
}

/// Deterministic structured verdict produced by every sandbox path or command check.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct SandboxDecision {
    /// Allow or deny outcome.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) verdict: SandboxVerdict,
    /// Stable machine-readable rule identifier (for example `ok`, `outside_workspace`, `sensitive_path`).
    #[serde(default)]
    pub(crate) rule: String,
    /// Concise human-readable explanation of the verdict.
    #[serde(default)]
    pub(crate) reason: String,
    /// Canonicalized target path when path resolution succeeded.
    #[get(skip)]
    #[serde(default)]
    pub(crate) resolved_path: Option<PathBuf>,
    /// Non-fatal advisory notes (such as proxy-free host-allowlist caveats).
    #[serde(default)]
    pub(crate) warnings: Vec<String>,
    /// Active backend under which the decision was computed.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) backend: SandboxBackend,
    /// Honest isolation level of the active backend.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) isolation_level: SandboxIsolationLevel,
}

/// Structured audit event stored in the bounded ring buffer of [`SandboxEngine`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct SandboxAuditEntry {
    /// Strictly increasing 1-based sequence number.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) seq: u64,
    /// Unix epoch timestamp in milliseconds when the event was recorded.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) timestamp_ms: u64,
    /// Action category (`path_read`, `path_write`, `path_execute`, `command_check`, `command_exec`, `policy_update`).
    #[serde(default)]
    pub(crate) action: String,
    /// Evaluated target path or command summary.
    #[serde(default)]
    pub(crate) target: String,
    /// Resulting verdict.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) verdict: SandboxVerdict,
    /// Sandbox mode in effect during the event.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) mode: SandboxMode,
    /// Sandbox backend in effect during the event.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) backend: SandboxBackend,
    /// Isolation level of `backend`.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) isolation_level: SandboxIsolationLevel,
    /// Machine-readable rule identifier.
    #[serde(default)]
    pub(crate) rule: String,
    /// Human-readable explanation.
    #[serde(default)]
    pub(crate) reason: String,
    /// Process exit code for executed commands.
    #[get(skip)]
    #[serde(default)]
    pub(crate) exit_code: Option<i32>,
    /// Elapsed wall-clock execution duration in milliseconds (`0` for non-executing checks).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) elapsed_ms: u64,
    /// Whether an executed command was terminated due to timeout.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) timed_out: bool,
}

/// Request describing a direct-binary or shell command to validate, plan, or run inside the sandbox.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct SandboxCommandRequest {
    /// Executable program path/name, or raw shell command line when `use_shell` is `true`.
    #[serde(default)]
    pub(crate) program: String,
    /// Explicit argument list passed directly to `program` when `use_shell` is `false`.
    #[serde(default)]
    pub(crate) args: Vec<String>,
    /// When `true`, `program` is executed through the platform shell after strict injection checks.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) use_shell: bool,
    /// Optional working directory (defaults to `policy.workspace_root`).
    #[get(skip)]
    #[serde(default)]
    pub(crate) cwd: Option<PathBuf>,
    /// Additional per-command environment overrides (still subject to secret scrubbing).
    #[serde(default)]
    pub(crate) env_overrides: BTreeMap<String, String>,
    /// Optional per-command wall-clock timeout override in milliseconds (capped by `SANDBOX_MAX_TIMEOUT_OVERRIDE_MS`).
    #[get(skip)]
    #[serde(default)]
    pub(crate) timeout_override_ms: Option<u64>,
    /// Optional declared read paths validated before launch.
    #[serde(default)]
    pub(crate) read_paths: Vec<PathBuf>,
    /// Optional declared write paths validated before launch.
    #[serde(default)]
    pub(crate) write_paths: Vec<PathBuf>,
}

/// Concrete backend launch specification produced by planning a validated command request.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct SandboxCommandPlan {
    /// Backend that will launch this plan.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) backend: SandboxBackend,
    /// Honest isolation level achieved by this plan.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) isolation_level: SandboxIsolationLevel,
    /// Host executable invoked directly by `Command::new`.
    #[serde(default)]
    pub(crate) launch_program: String,
    /// Ordered argument vector passed directly without an extra shell layer.
    #[serde(default)]
    pub(crate) launch_args: Vec<String>,
    /// Canonical working directory set on the spawned process.
    #[serde(default)]
    pub(crate) working_dir: PathBuf,
    /// Sanitized environment map applied after `env_clear()`.
    #[serde(default)]
    pub(crate) env: BTreeMap<String, String>,
    /// Sorted list of environment variable names scrubbed for secret or loader-injection safety.
    #[serde(default)]
    pub(crate) scrubbed_env_keys: Vec<String>,
    /// Generated macOS Seatbelt SBPL profile text when `backend` is `MacosSeatbelt`.
    #[get(skip)]
    #[serde(default)]
    pub(crate) seatbelt_profile: Option<String>,
    /// Non-fatal advisory notes produced while planning.
    #[serde(default)]
    pub(crate) warnings: Vec<String>,
}

/// Captured outcome of executing a command inside [`SandboxEngine`].
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct SandboxCommandOutput {
    /// Policy decision that authorized execution.
    #[serde(default)]
    pub(crate) decision: SandboxDecision,
    /// Final process exit code (`124` on timeout, `130` on cancellation, `-1` when signal-terminated).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) exit_code: i32,
    /// Captured UTF-8 stdout truncated safely at `max_stdout_bytes`.
    #[serde(default)]
    pub(crate) stdout: String,
    /// Captured UTF-8 stderr truncated safely at `max_stderr_bytes`.
    #[serde(default)]
    pub(crate) stderr: String,
    /// Whether stdout exceeded `max_stdout_bytes` and was truncated.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) stdout_truncated: bool,
    /// Whether stderr exceeded `max_stderr_bytes` and was truncated.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) stderr_truncated: bool,
    /// Whether the child process exceeded its wall-clock timeout and was terminated.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) timed_out: bool,
    /// Whether the child process was stopped by cooperative cancellation.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) cancelled: bool,
    /// Elapsed wall-clock execution duration in milliseconds.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) elapsed_ms: u64,
    /// Backend that executed the command.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) backend: SandboxBackend,
    /// Honest isolation level achieved during execution.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) isolation_level: SandboxIsolationLevel,
    /// Sorted environment variable names scrubbed prior to launch.
    #[serde(default)]
    pub(crate) scrubbed_env_keys: Vec<String>,
}

/// Point-in-time snapshot of the sandbox policy, capabilities, counters, and recent audit log.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct SandboxStatusSnapshot {
    /// Active sandbox policy.
    #[serde(default)]
    pub(crate) policy: SandboxPolicy,
    /// Probed host capabilities.
    #[serde(default)]
    pub(crate) capabilities: SandboxCapabilities,
    /// Most recent audit entries in ascending sequence order.
    #[serde(default)]
    pub(crate) recent_audit: Vec<SandboxAuditEntry>,
    /// Cumulative count of `Allow` audit events recorded by this engine.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) total_allowed: u64,
    /// Cumulative count of `Deny` audit events recorded by this engine.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) total_denied: u64,
}

/// Internal mutable state of [`SandboxEngine`] protected by `tokio::sync::RwLock`.
#[derive(Debug)]
pub(crate) struct SandboxEngineState {
    /// Active policy.
    pub(crate) policy: SandboxPolicy,
    /// Probed or injected host capabilities.
    pub(crate) capabilities: SandboxCapabilities,
    /// Bounded audit ring buffer ordered oldest-to-newest.
    pub(crate) audit: VecDeque<SandboxAuditEntry>,
    /// Next 1-based audit sequence number.
    pub(crate) next_seq: u64,
    /// Cumulative allow counter.
    pub(crate) total_allowed: u64,
    /// Cumulative deny counter.
    pub(crate) total_denied: u64,
}

/// Thread-safe, fail-closed cross-platform sandbox policy evaluator, planner, and executor.
#[derive(Clone, Debug)]
pub struct SandboxEngine {
    /// Shared mutable engine state guarded exclusively by `tokio::sync::RwLock`.
    pub(crate) inner: Arc<RwLock<SandboxEngineState>>,
}
