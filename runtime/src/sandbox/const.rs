/// Default ring-buffer capacity for retained sandbox audit entries.
pub const SANDBOX_DEFAULT_AUDIT_CAPACITY: usize = 256;

/// Default maximum wall-clock execution time in milliseconds for a sandboxed command.
pub const SANDBOX_DEFAULT_TIMEOUT_MS: u64 = 120_000;

/// Maximum explicit per-command wall-clock timeout override in milliseconds (`10` minutes).
pub const SANDBOX_MAX_TIMEOUT_OVERRIDE_MS: u64 = 600_000;

/// Default maximum CPU time limit in seconds applied by rlimit-capable backends.
pub const SANDBOX_DEFAULT_MAX_CPU_SECS: u64 = 60;

/// Default maximum number of concurrent processes/threads applied by rlimit-capable backends.
pub const SANDBOX_DEFAULT_MAX_PROCS: u64 = 128;

/// Default maximum address-space memory limit in MiB applied by rlimit-capable backends.
pub const SANDBOX_DEFAULT_MAX_MEMORY_MB: u64 = 2048;

/// Default maximum open file descriptors applied by rlimit-capable backends.
pub const SANDBOX_DEFAULT_MAX_OPEN_FILES: u64 = 1024;

/// Default maximum captured stderr bytes per sandboxed command invocation.
pub const SANDBOX_DEFAULT_MAX_STDERR_BYTES: usize = 262_144;

/// Default maximum captured stdout bytes per sandboxed command invocation.
pub const SANDBOX_DEFAULT_MAX_STDOUT_BYTES: usize = 262_144;

/// Whether OS-enforced sandbox isolation is required by default on the current target (`true` on macOS and Linux).
pub(crate) const SB_DEFAULT_REQUIRE_OS_ISOLATION: bool =
    cfg!(any(target_os = "macos", target_os = "linux"));

/// Whether path component comparisons ignore case on the current target (`true` on macOS and Windows).
pub(crate) const SB_CASE_INSENSITIVE_PATHS: bool =
    cfg!(any(target_os = "macos", target_os = "windows"));

/// NUL byte value rejected from all paths, arguments, environment entries, and SBPL profiles.
pub(crate) const SB_NUL_BYTE: u8 = 0;

/// ASCII dot byte used when validating wildcard DNS subdomain boundaries.
pub(crate) const SB_DOT_BYTE: u8 = b'.';

/// Bytes per mebibyte used when converting `max_memory_mb` to `prlimit --as` byte counts.
pub(crate) const SB_BYTES_PER_MIB: u64 = 1024 * 1024;

/// Mask isolating the top two bits of a UTF-8 byte to detect continuation bytes (`10xxxxxx`).
pub(crate) const SB_UTF8_CONT_MASK: u8 = 0b1100_0000;

/// Expected masked tag value for a UTF-8 continuation byte.
pub(crate) const SB_UTF8_CONT_TAG: u8 = 0b1000_0000;

/// Maximum symlink expansions allowed while canonicalizing a single path before failing as a loop.
pub(crate) const SB_MAX_SYMLINK_DEPTH: usize = 40;

/// Polling cadence in milliseconds while waiting on a sandboxed child process.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SB_POLL_INTERVAL_MS: u64 = 10;

/// Exit code assigned when a sandboxed process is stopped by cooperative cancellation.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SB_CANCELLED_EXIT_CODE: i32 = 130;

/// Stream read buffer size in bytes for bounded stdout/stderr draining.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SB_READ_CHUNK_BYTES: usize = 8192;

/// Win32 `CREATE_NEW_PROCESS_GROUP` creation flag isolating child console signals.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const SB_WIN_CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

/// Win32 `CREATE_NO_WINDOW` creation flag preventing detached console window popups.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const SB_WIN_CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Canonical path to the macOS Seatbelt launcher binary.
pub(crate) const SB_BIN_SEATBELT: &str = "/usr/bin/sandbox-exec";

/// Default binary name for Linux bubblewrap (`bwrap`).
pub(crate) const SB_BIN_BWRAP: &str = "bwrap";

/// Default binary name for Linux `unshare`.
pub(crate) const SB_BIN_UNSHARE: &str = "unshare";

/// Default binary name for Linux `prlimit`.
pub(crate) const SB_BIN_PRLIMIT: &str = "prlimit";

/// POSIX `/bin/kill` binary used to terminate a child process group on timeout or cancellation.
#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const SB_BIN_KILL: &str = "/bin/kill";

/// POSIX `kill` signal option flag.
#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const SB_KILL_SIG_NAME: &str = "KILL";

/// Directory name prefix for private per-invocation sandbox temporary directories.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const SB_TEMP_DIR_PREFIX: &str = "euv-sb-tmp";

/// POSIX environment variable naming the `euv-agent` persistent data directory.
pub(crate) const SB_ENV_EUV_AGENT_DATA_DIR: &str = "EUV_AGENT_DATA_DIR";

/// POSIX environment variable overriding the per-process temporary directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SB_ENV_TMPDIR: &str = "TMPDIR";

/// Cross-platform environment variable overriding the per-process temporary directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SB_ENV_TEMP: &str = "TEMP";

/// Git environment variable redirecting global user Git configuration away from the host home directory.
#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const SB_ENV_GIT_CONFIG_GLOBAL: &str = "GIT_CONFIG_GLOBAL";

/// Git environment variable disabling system-wide Git configuration reads inside the sandbox.
#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const SB_ENV_GIT_CONFIG_NOSYSTEM: &str = "GIT_CONFIG_NOSYSTEM";

/// Windows verbatim UNC path prefix stripped before containment checks.
pub(crate) const SB_WIN_VERBATIM_UNC_PREFIX: &str = r"\\?\UNC\";

/// Windows verbatim local path prefix stripped before containment checks.
pub(crate) const SB_WIN_VERBATIM_PREFIX: &str = r"\\?\";

/// Git repository metadata directory segment.
pub(crate) const SB_GIT_DIR: &str = ".git";

/// Git hooks subdirectory segment denied inside confined roots.
pub(crate) const SB_GIT_HOOKS_SEG: &str = "hooks";

/// Git config filename segment denied for writes inside confined roots.
pub(crate) const SB_GIT_CONFIG_SEG: &str = "config";

/// Relative subpath for a repository's Git hooks directory.
pub(crate) const SB_GIT_HOOKS_REL: &str = ".git/hooks";

/// Relative subpath for a repository's Git configuration file.
pub(crate) const SB_GIT_CONFIG_REL: &str = ".git/config";

/// Windows process-tree termination utility.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const SB_BIN_TASKKILL: &str = "taskkill";

/// POSIX environment variable naming the user home directory.
pub(crate) const SB_ENV_HOME: &str = "HOME";

/// Windows environment variable naming the user profile directory.
pub(crate) const SB_ENV_USERPROFILE: &str = "USERPROFILE";

/// Environment variable listing executable search directories.
#[cfg(all(
    not(target_arch = "wasm32"),
    any(target_os = "linux", target_os = "macos")
))]
pub(crate) const SB_ENV_PATH: &str = "PATH";

/// Environment variable pointing to the user's Rustup toolchain home directory.
pub(crate) const SB_ENV_RUSTUP_HOME: &str = "RUSTUP_HOME";

/// Environment variable pointing to the user's Cargo home directory.
pub(crate) const SB_ENV_CARGO_HOME: &str = "CARGO_HOME";

/// macOS environment variable redirecting `xcrun` cache writes into the private sandbox temp directory.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const SB_ENV_XCRUN_CACHE_PATH: &str = "XCRUN_CACHE_PATH";

/// macOS environment variable overriding Darwin's per-user temporary directory for `xcrun` and system tools.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const SB_ENV_DARWIN_USER_TEMP_DIR: &str = "DARWIN_USER_TEMP_DIR";

/// Filename for the private per-invocation `xcrun` cache inside the sandbox temp directory.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const SB_XCRUN_CACHE_FILE: &str = "xcrun_db";

/// Standard macOS developer binary directories appended to sandboxed `PATH` when missing (for Finder/Dock GUI launches).
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const SB_MACOS_EXTRA_PATH_DIRS: [&str; 3] =
    ["/opt/homebrew/bin", "/opt/homebrew/sbin", "/usr/local/bin"];

/// Standard Unix search directories checked when locating Linux sandbox binaries.
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub(crate) const SB_LINUX_SEARCH_DIRS: [&str; 4] =
    ["/usr/bin", "/bin", "/usr/local/bin", "/usr/sbin"];

/// Platform identifier for macOS.
pub(crate) const SB_PLAT_MACOS: &str = "macos";

/// Platform identifier for Linux.
pub(crate) const SB_PLAT_LINUX: &str = "linux";

/// Platform identifier for Windows.
pub(crate) const SB_PLAT_WINDOWS: &str = "windows";

/// Platform identifier for Android.
pub(crate) const SB_PLAT_ANDROID: &str = "android";

/// Platform identifier for iOS.
pub(crate) const SB_PLAT_IOS: &str = "ios";

/// Platform identifier for WebAssembly.
pub(crate) const SB_PLAT_WASM32: &str = "wasm32";

/// String label for `SandboxMode::ReadOnly`.
pub(crate) const SB_MODE_READ_ONLY: &str = "read_only";

/// String label for `SandboxMode::WorkspaceWrite`.
pub(crate) const SB_MODE_WORKSPACE_WRITE: &str = "workspace_write";

/// String label for `SandboxMode::Restricted`.
pub(crate) const SB_MODE_RESTRICTED: &str = "restricted";

/// String label for `SandboxMode::FullAccess`.
pub(crate) const SB_MODE_FULL_ACCESS: &str = "full_access";

/// String label for `SandboxMode::Disabled`.
pub(crate) const SB_MODE_DISABLED: &str = "disabled";

/// Accepted parse aliases for `SandboxMode::ReadOnly`.
pub(crate) const SB_MODE_ALIASES_RO: [&str; 3] = ["read_only", "readonly", "read-only"];

/// Accepted parse aliases for `SandboxMode::WorkspaceWrite`.
pub(crate) const SB_MODE_ALIASES_WW: [&str; 4] =
    ["workspace_write", "workspace-write", "workspace", "default"];

/// Accepted parse aliases for `SandboxMode::Restricted`.
pub(crate) const SB_MODE_ALIASES_RES: [&str; 2] = ["restricted", "strict"];

/// Accepted parse aliases for `SandboxMode::FullAccess`.
pub(crate) const SB_MODE_ALIASES_FULL: [&str; 3] = ["full_access", "full-access", "full"];

/// Accepted parse aliases for `SandboxMode::Disabled`.
pub(crate) const SB_MODE_ALIASES_DIS: [&str; 2] = ["disabled", "none"];

/// Label for `SandboxNetworkPolicy::DenyAll`.
pub(crate) const SB_NET_DENY_ALL: &str = "deny_all";

/// Label for `SandboxNetworkPolicy::LoopbackOnly`.
pub(crate) const SB_NET_LOOPBACK_ONLY: &str = "loopback_only";

/// Label for `SandboxNetworkPolicy::AllowHosts`.
pub(crate) const SB_NET_ALLOW_HOSTS: &str = "allow_hosts";

/// Label for `SandboxNetworkPolicy::AllowAll`.
pub(crate) const SB_NET_ALLOW_ALL: &str = "allow_all";

/// Accepted loopback hostnames and literals.
pub(crate) const SB_LOOPBACK_HOSTS: [&str; 4] = ["localhost", "127.0.0.1", "::1", "[::1]"];

/// Label for `SandboxBackend::MacosSeatbelt`.
pub(crate) const SB_BACK_SEATBELT: &str = "macos_seatbelt";

/// Label for `SandboxBackend::LinuxBubblewrap`.
pub(crate) const SB_BACK_BWRAP: &str = "linux_bubblewrap";

/// Label for `SandboxBackend::LinuxUnsharePrlimit`.
pub(crate) const SB_BACK_UNSHARE_PRLIMIT: &str = "linux_unshare_prlimit";

/// Label for `SandboxBackend::LinuxPrlimit`.
pub(crate) const SB_BACK_PRLIMIT: &str = "linux_prlimit";

/// Label for `SandboxBackend::WindowsRestricted`.
pub(crate) const SB_BACK_WINDOWS: &str = "windows_restricted";

/// Label for `SandboxBackend::AppContainer`.
pub(crate) const SB_BACK_APP_CONTAINER: &str = "app_container";

/// Label for `SandboxBackend::WasmPolicyOnly`.
pub(crate) const SB_BACK_WASM: &str = "wasm_policy_only";

/// Label for `SandboxBackend::PolicyOnly`.
pub(crate) const SB_BACK_POLICY_ONLY: &str = "policy_only";

/// Label for `SandboxBackend::Unsupported`.
pub(crate) const SB_BACK_UNSUPPORTED: &str = "unsupported";

/// Label for `SandboxIsolationLevel::OsKernelContainer`.
pub(crate) const SB_ISO_CONTAINER: &str = "os_kernel_container";

/// Label for `SandboxIsolationLevel::OsProfile`.
pub(crate) const SB_ISO_PROFILE: &str = "os_profile";

/// Label for `SandboxIsolationLevel::ProcessRlimit`.
pub(crate) const SB_ISO_RLIMIT: &str = "process_rlimit";

/// Label for `SandboxIsolationLevel::PolicyOnly`.
pub(crate) const SB_ISO_POLICY_ONLY: &str = "policy_only";

/// Label for `SandboxIsolationLevel::None`.
pub(crate) const SB_ISO_NONE: &str = "none";

/// Label for `SandboxAccessKind::Read`.
pub(crate) const SB_ACCESS_READ: &str = "read";

/// Label for `SandboxAccessKind::Write`.
pub(crate) const SB_ACCESS_WRITE: &str = "write";

/// Label for `SandboxAccessKind::Execute`.
pub(crate) const SB_ACCESS_EXECUTE: &str = "execute";

/// Label for `SandboxVerdict::Allow`.
pub(crate) const SB_VERDICT_ALLOW: &str = "allow";

/// Label for `SandboxVerdict::Deny`.
pub(crate) const SB_VERDICT_DENY: &str = "deny";

/// Audit action name for read path checks.
pub(crate) const SB_ACT_PATH_READ: &str = "path_read";

/// Audit action name for write path checks.
pub(crate) const SB_ACT_PATH_WRITE: &str = "path_write";

/// Audit action name for execute path checks.
pub(crate) const SB_ACT_PATH_EXEC: &str = "path_execute";

/// Audit action name for command policy checks.
pub(crate) const SB_ACT_CMD_CHECK: &str = "command_check";

/// Audit action name for command executions.
pub(crate) const SB_ACT_CMD_EXEC: &str = "command_exec";

/// Audit action name for policy updates.
pub(crate) const SB_ACT_POLICY_UPDATE: &str = "policy_update";

/// Audit target text recorded when the sandbox policy is replaced.
pub(crate) const SB_TARGET_POLICY: &str = "sandbox_policy";

/// Rule code emitted when a request passes policy validation.
pub(crate) const SB_RULE_OK: &str = "ok";

/// Rule code emitted when a path or argument contains a NUL byte.
pub(crate) const SB_RULE_NULL_BYTE: &str = "null_byte";

/// Rule code emitted when a path matches a default-denied sensitive location.
pub(crate) const SB_RULE_SENSITIVE_PATH: &str = "sensitive_path";

/// Rule code emitted when a path matches an explicit policy deny entry.
pub(crate) const SB_RULE_DENIED_PATH: &str = "denied_path";

/// Rule code emitted when a path resolves outside all permitted roots.
pub(crate) const SB_RULE_OUTSIDE_WS: &str = "outside_workspace";

/// Rule code emitted when a write or mutating command runs under a read-only mode.
pub(crate) const SB_RULE_READ_ONLY: &str = "read_only_mode";

/// Rule code emitted when a command is explicitly denied.
pub(crate) const SB_RULE_CMD_DENIED: &str = "command_denied";

/// Rule code emitted when a command is absent from a required allowlist.
pub(crate) const SB_RULE_CMD_NOT_ALLOWED: &str = "command_not_allowed";

/// Rule code emitted when shell injection metacharacters or disallowed shell use are detected.
pub(crate) const SB_RULE_SHELL_INJECTION: &str = "shell_injection";

/// Rule code emitted when a dangerous command pattern is matched.
pub(crate) const SB_RULE_DANGEROUS_PATTERN: &str = "dangerous_pattern";

/// Rule code emitted when a network client command is blocked by `DenyAll`.
pub(crate) const SB_RULE_NETWORK_DENIED: &str = "network_denied";

/// Rule code emitted when a target host violates `LoopbackOnly` or `AllowHosts`.
pub(crate) const SB_RULE_HOST_NOT_ALLOWED: &str = "host_not_allowed";

/// Rule code emitted when `FullAccess` or `Disabled` lacks its explicit confirmation flag.
pub(crate) const SB_RULE_OVERRIDE_REQUIRED: &str = "override_required";

/// Rule code emitted when the active target backend forbids local process execution.
pub(crate) const SB_RULE_EXEC_UNSUPPORTED: &str = "exec_unsupported";

/// Rule code emitted when `require_os_isolation` is set without an OS-enforced backend.
pub(crate) const SB_RULE_OS_ISO_REQUIRED: &str = "os_isolation_required";

/// Rule code emitted when an empty command line or program name is passed.
pub(crate) const SB_RULE_EMPTY_CMD: &str = "empty_command";

/// Rule code emitted when path canonicalization or working directory validation fails.
pub(crate) const SB_RULE_INVALID_PATH: &str = "invalid_path";

/// Rule code emitted when SBPL or backend launch plan generation fails.
pub(crate) const SB_RULE_PLAN_FAILED: &str = "plan_failed";

/// Rule code emitted when spawning the sandboxed process fails.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SB_RULE_SPAWN_FAILED: &str = "spawn_failed";

/// Human-readable reason for allowed decisions.
pub(crate) const SB_MSG_ALLOWED: &str = "allowed by sandbox policy";

/// Error message when a path or string contains an embedded NUL byte.
pub(crate) const SB_ERR_NUL_BYTE: &str = "input contains forbidden NUL byte";

/// Error message when tilde expansion cannot locate a home directory.
pub(crate) const SB_ERR_NO_HOME: &str = "unable to resolve home directory for `~` path";

/// Error message when symlink traversal exceeds `SB_MAX_SYMLINK_DEPTH`.
pub(crate) const SB_ERR_SYMLINK_LOOP: &str = "symlink depth limit exceeded";

/// Error message when reading a symlink target fails.
pub(crate) const SB_ERR_SYMLINK_READ: &str = "failed to resolve symlink target";

/// Error message when a relative path tries to traverse above an unrooted base.
pub(crate) const SB_ERR_ESCAPES_ROOT: &str = "relative path escapes root boundary";

/// Error message when path metadata access is denied by the host OS.
pub(crate) const SB_ERR_PATH_PERMISSION: &str = "permission denied while inspecting path";

/// Error message when a command is empty.
pub(crate) const SB_ERR_EMPTY_CMD: &str = "command cannot be empty";

/// Error message when a write target is a hard-linked file (`nlink > 1`).
#[cfg(all(not(target_arch = "wasm32"), unix))]
pub(crate) const SB_ERR_HARDLINK: &str =
    "refusing to write through a hard-linked file (link count > 1)";

/// Error message when a traversed path prefix is not a directory.
pub(crate) const SB_ERR_NOT_A_DIR: &str = "path component is not a directory";

/// Error message prefix when inspecting path metadata fails with an unexpected OS error.
pub(crate) const SB_ERR_PATH_IO: &str = "failed to inspect path metadata";

/// Error message when `AllowHosts` cannot be enforced at the OS sandbox layer without an egress proxy.
pub(crate) const SB_ERR_ALLOW_HOSTS_UNSUPPORTED: &str = "AllowHosts network policy cannot be enforced by the OS sandbox backend without an egress proxy; refusing fail-closed";

/// Error message when `LoopbackOnly` cannot be enforced safely by Linux namespace backends.
pub(crate) const SB_ERR_BWRAP_LOOPBACK_UNSUPPORTED: &str = "LoopbackOnly network policy cannot be enforced safely by isolated Linux network namespaces without an active loopback interface; refusing fail-closed";

/// Error message when private per-run sandbox temp directory creation fails.
#[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
pub(crate) const SB_ERR_TEMP_DIR_CREATE: &str =
    "failed to create private sandbox temporary directory";

/// Error message when `FullAccess` is requested without confirmation.
pub(crate) const SB_ERR_FULL_CONFIRM: &str =
    "FullAccess mode requires explicit full_access_confirmed = true";

/// Error message when `Disabled` is requested without override.
pub(crate) const SB_ERR_DISABLED_OVERRIDE: &str =
    "Disabled mode requires explicit disabled_override = true";

/// Error message when local process execution is unavailable on the active platform backend.
pub(crate) const SB_ERR_EXEC_UNSUPPORTED: &str =
    "local process execution is denied by the active platform sandbox backend";

/// Error message when OS-enforced isolation is required but unavailable.
pub(crate) const SB_ERR_OS_ISO_REQUIRED: &str =
    "policy requires OS-enforced sandbox isolation, which is unavailable on this backend";

/// Error message when shell invocation is requested in `Restricted` mode.
pub(crate) const SB_ERR_NO_SHELL_RESTRICTED: &str =
    "shell invocation is forbidden in Restricted sandbox mode";

/// Error message when a path fails containment outside workspace and allowed roots.
pub(crate) const SB_ERR_OUTSIDE_WS: &str = "path resolves outside allowed workspace roots";

/// Error message when a path resolves inside a sensitive default-denied location.
pub(crate) const SB_ERR_SENSITIVE_PATH: &str = "path matches a default-denied sensitive location";

/// Error message when a path matches an explicit policy deny path.
pub(crate) const SB_ERR_DENIED_PATH: &str = "path matches an explicit policy deny entry";

/// Error message when a write occurs in a read-only sandbox mode.
pub(crate) const SB_ERR_READ_ONLY_WRITE: &str = "write access is denied in read-only sandbox mode";

/// Error message when a non-read-only command runs in `ReadOnly` mode.
pub(crate) const SB_ERR_READ_ONLY_CMD: &str = "command is not permitted in ReadOnly sandbox mode";

/// Error message when a shell redirection operator appears in `ReadOnly` mode.
pub(crate) const SB_ERR_READ_ONLY_SHELL_OP: &str =
    "shell control or redirection operators are forbidden in ReadOnly mode";

/// Error message when `Restricted` mode has an empty allowlist.
pub(crate) const SB_ERR_RESTRICTED_EMPTY: &str =
    "Restricted mode requires a non-empty allowed_commands list";

/// Error message when a policy lacks non-empty environment key safety or network access.
pub(crate) const SB_ERR_NETWORK_DENIED: &str =
    "network command is blocked by DenyAll egress policy";

/// Error message when a policy update audit entry is appended.
pub(crate) const SB_MSG_POLICY_UPDATED: &str = "sandbox policy updated";

/// Warning attached when `AllowHosts` cannot be enforced by the OS kernel without an egress proxy.
pub(crate) const SB_WARN_ALLOW_HOSTS_ADVISORY: &str = "per-host egress filtering is enforced at policy check time; use an egress proxy for kernel-level host enforcement";

/// Warning attached when a host backend provides only policy-level guards.
pub(crate) const SB_WARN_POLICY_ONLY: &str =
    "running with policy-only confinement; no OS-native container or profile wrapper is active";

/// Capability note emitted when macOS Seatbelt is present.
pub(crate) const SB_NOTE_MACOS_SEATBELT: &str =
    "macOS sandbox-exec Seatbelt profile isolation is available";

/// Capability note emitted when macOS Seatbelt is missing.
pub(crate) const SB_NOTE_MACOS_MISSING: &str =
    "/usr/bin/sandbox-exec not found; falling back to policy-only guards";

/// Capability note emitted when Linux bubblewrap is active.
pub(crate) const SB_NOTE_LINUX_BWRAP: &str =
    "Linux bubblewrap namespace and mount container isolation is available";

/// Capability note emitted when Linux unshare+prlimit is active.
pub(crate) const SB_NOTE_LINUX_UNSHARE: &str = "Linux unshare + prlimit isolation is available (install bwrap for full mount container isolation)";

/// Capability note emitted when only Linux prlimit is active.
pub(crate) const SB_NOTE_LINUX_PRLIMIT: &str =
    "Linux prlimit resource limits are available without filesystem namespace isolation";

/// Capability note emitted when no Linux OS sandbox binary is found.
pub(crate) const SB_NOTE_LINUX_POLICY: &str =
    "neither bwrap, unshare, nor prlimit was found; falling back to policy-only guards";

/// Capability note emitted on Windows.
pub(crate) const SB_NOTE_WINDOWS: &str = "Windows restricted-environment and isolated process-group policy guard active (no kernel container)";

/// Capability note emitted on mobile app-container platforms.
pub(crate) const SB_NOTE_APP_CONTAINER: &str =
    "mobile app-container path jail active; local shell/process execution is explicitly denied";

/// Capability note emitted on WebAssembly.
pub(crate) const SB_NOTE_WASM: &str =
    "WebAssembly policy-only path jail active; local process execution is explicitly denied";

/// Capability note emitted on unrecognized targets.
pub(crate) const SB_NOTE_UNSUPPORTED: &str =
    "unsupported host platform; local process execution is denied fail-closed";

/// Default sensitive subpaths under the user's home directory.
pub(crate) const SB_DEFAULT_DENIED_HOME_SUBPATHS: [&str; 23] = [
    ".ssh",
    ".aws",
    ".gnupg",
    ".kube",
    ".docker",
    ".config/gcloud",
    ".config/euv-agent",
    ".azure",
    ".euv-agent",
    ".netrc",
    ".npmrc",
    ".pypirc",
    ".git-credentials",
    ".cargo/credentials",
    ".cargo/credentials.toml",
    ".vault-token",
    ".password-store",
    "Library/Keychains",
    "Library/Application Support/euv-agent",
    "AppData/Roaming/Microsoft/Credentials",
    "AppData/Roaming/Microsoft/Protect",
    "AppData/Local/Microsoft/Credentials",
    ".local/share/keyrings",
];

/// Default sensitive absolute system paths denied across all platforms.
pub(crate) const SB_DEFAULT_DENIED_ABS_PATHS: [&str; 11] = [
    "/etc/shadow",
    "/etc/gshadow",
    "/etc/master.passwd",
    "/etc/sudoers",
    "/etc/sudoers.d",
    "/private/etc/shadow",
    "/private/etc/master.passwd",
    "/private/etc/sudoers",
    "/private/etc/sudoers.d",
    "/root/.ssh",
    "/proc/kcore",
];

/// Directory component names denied wherever they appear when sensitive defaults are enabled (matched case-insensitively).
pub(crate) const SB_DEFAULT_DENIED_COMPONENTS: [&str; 9] = [
    ".ssh",
    ".aws",
    ".gnupg",
    ".kube",
    ".docker",
    ".euv-agent",
    "SecretVault",
    "Keychains",
    "keyrings",
];

/// Exact filenames denied when sensitive defaults are enabled.
pub(crate) const SB_DEFAULT_DENIED_FILENAMES: [&str; 18] = [
    ".env",
    ".npmrc",
    ".pypirc",
    ".netrc",
    ".git-credentials",
    "id_rsa",
    "id_dsa",
    "id_ecdsa",
    "id_ed25519",
    "shadow",
    "master.passwd",
    "credentials.toml",
    "credentials.json",
    "secrets.yaml",
    "secrets.yml",
    "secrets.json",
    "secretvault",
    "secret_vault.json",
];

/// Exact `.env` filename matched when masking secrets inside bubblewrap mounts.
pub(crate) const SB_DOTENV_NAME: &str = ".env";

/// Filename prefix denied when sensitive defaults are enabled (matches `.env.local`, `.env.production`, etc.).
pub(crate) const SB_DOTENV_PREFIX: &str = ".env.";

/// Non-secret `.env.*` template filenames exempted from sensitive-path blocking.
pub(crate) const SB_DOTENV_SAFE_EXEMPTIONS: [&str; 3] =
    [".env.example", ".env.sample", ".env.template"];

/// Standard POSIX safe device node paths permitted for redirection and arguments without workspace escape errors.
pub(crate) const SB_SAFE_DEVICE_PATHS: [&str; 5] = [
    "/dev/null",
    "/dev/zero",
    "/dev/tty",
    "/dev/stdout",
    "/dev/stderr",
];

/// Sandbox deny rule codes that escalate to interactive user approval when `PermissionMode != PlanReadOnly`.
pub(crate) const SB_ESCALATABLE_RULES: [&str; 7] = [
    SB_RULE_OUTSIDE_WS,
    SB_RULE_NETWORK_DENIED,
    SB_RULE_HOST_NOT_ALLOWED,
    SB_RULE_SENSITIVE_PATH,
    SB_RULE_CMD_DENIED,
    SB_RULE_DANGEROUS_PATTERN,
    SB_RULE_SHELL_INJECTION,
];

/// CLI flag prefixes whose `=value` payloads carry format strings, patterns, or headers rather than filesystem paths.
pub(crate) const SB_NON_PATH_FLAGS: [&str; 31] = [
    "--format",
    "--pretty",
    "--pattern",
    "--regex",
    "--regexp",
    "--filter",
    "--glob",
    "--iglob",
    "--include",
    "--exclude",
    "--header",
    "--data",
    "--body",
    "--message",
    "--expr",
    "--match",
    "--replace",
    "--query",
    "--grep",
    "--author",
    "--committer",
    "--since",
    "--until",
    "--user-agent",
    "--referer",
    "--cookie",
    "-e",
    "-h",
    "-d",
    "-m",
    "-g",
];

/// Shell reserved keywords that may precede an actual command name in compound shell scripts.
pub(crate) const SB_SHELL_KEYWORDS: [&str; 16] = [
    "if", "then", "else", "elif", "fi", "for", "in", "do", "done", "while", "until", "case",
    "esac", "{", "}", "!",
];

/// Prefix inside a Git worktree `.git` file pointing to the worktree's Git metadata directory.
pub(crate) const SB_GIT_GITDIR_PREFIX: &str = "gitdir:";

/// Filename inside a Git worktree metadata directory naming the shared `.git` common directory.
pub(crate) const SB_GIT_COMMONDIR_FILE: &str = "commondir";

/// Prefix used in formatted sandbox denial error messages (`"sandbox denied ("`).
pub(crate) const SB_DENIED_ERR_PREFIX: &str = "sandbox denied (";

/// Lowercased `file://` URL scheme prefix checked across all targets including WebAssembly.
pub(crate) const SB_FILE_SCHEME_PREFIX: &str = "file://";

/// Lowercased file extensions denied when sensitive defaults are enabled.
pub(crate) const SB_DEFAULT_DENIED_EXTENSIONS: [&str; 8] = [
    "pem",
    "key",
    "p12",
    "pfx",
    "kdbx",
    "keychain",
    "keychain-db",
    "jks",
];

/// Default non-secret environment variables inherited from the host when present.
pub(crate) const SB_DEFAULT_ALLOWED_ENV_VARS: [&str; 13] = [
    "PATH",
    "LANG",
    "LC_ALL",
    "LC_CTYPE",
    "TERM",
    "TZ",
    "NO_COLOR",
    "COLORTERM",
    "TMPDIR",
    "RUST_BACKTRACE",
    "SystemRoot",
    "COMSPEC",
    "PATHEXT",
];

/// Uppercased environment variable suffixes unconditionally scrubbed unless `Disabled` override is set.
pub(crate) const SB_DEFAULT_SECRET_SUFFIXES: [&str; 13] = [
    "_KEY",
    "_SECRET",
    "_TOKEN",
    "_PASSWORD",
    "_PASSWD",
    "_CREDENTIAL",
    "_CREDENTIALS",
    "_APIKEY",
    "_AUTH",
    "_COOKIE",
    "_SESSION",
    "_CERT",
    "_PEM",
];

/// Uppercased exact environment variable names unconditionally scrubbed unless `Disabled` override is set.
pub(crate) const SB_DEFAULT_SECRET_EXACT: [&str; 12] = [
    "API_KEY",
    "AUTHORIZATION",
    "PRIVATE_KEY",
    "SECRET",
    "TOKEN",
    "PASSWORD",
    "DATABASE_URL",
    "REDIS_URL",
    "COOKIE",
    "SSH_AUTH_SOCK",
    "SSH_AGENT_PID",
    "EUV_AGENT_SECRET_KEY",
];

/// Dynamic-loader and interpreter injection environment variables blocked in all non-disabled modes.
pub(crate) const SB_DANGEROUS_ENV_KEYS: [&str; 14] = [
    "LD_PRELOAD",
    "LD_LIBRARY_PATH",
    "LD_AUDIT",
    "DYLD_INSERT_LIBRARIES",
    "DYLD_LIBRARY_PATH",
    "DYLD_FRAMEWORK_PATH",
    "DYLD_FALLBACK_LIBRARY_PATH",
    "BASH_ENV",
    "ENV",
    "IFS",
    "NODE_OPTIONS",
    "PYTHONSTARTUP",
    "RUBYOPT",
    "PERL5OPT",
];

/// Destructive or privilege-escalation binaries denied by default.
pub(crate) const SB_DEFAULT_DENIED_COMMANDS: [&str; 36] = [
    "sudo",
    "su",
    "doas",
    "pkexec",
    "mkfs",
    "fdisk",
    "parted",
    "diskutil",
    "dd",
    "shutdown",
    "reboot",
    "halt",
    "poweroff",
    "init",
    "telinit",
    "passwd",
    "chpasswd",
    "useradd",
    "userdel",
    "usermod",
    "visudo",
    "mount",
    "umount",
    "insmod",
    "rmmod",
    "modprobe",
    "kexec",
    "chroot",
    "iptables",
    "nft",
    "ufw",
    "pfctl",
    "launchctl",
    "systemctl",
    "crontab",
    "regedit",
];

/// Network client binaries checked against `SandboxNetworkPolicy`.
pub(crate) const SB_NETWORK_COMMANDS: [&str; 16] = [
    "curl", "wget", "fetch", "ssh", "scp", "sftp", "rsync", "nc", "ncat", "netcat", "socat",
    "telnet", "ftp", "nmap", "ping", "dig",
];

/// Shell interpreter basenames whose inline command-string argument is inspected for injection.
pub(crate) const SB_SHELL_WRAPPERS: [&str; 9] = [
    "sh",
    "bash",
    "zsh",
    "dash",
    "ash",
    "ksh",
    "fish",
    "cmd",
    "powershell",
];

/// Additional read-only commands accepted in `ReadOnly` mode alongside `READ_ONLY_SHELL_PREFIXES`.
pub(crate) const SB_EXTRA_READ_ONLY_COMMANDS: [&str; 10] = [
    "stat", "file", "basename", "dirname", "realpath", "date", "true", "false", "test", "env",
];

/// Shell metacharacters rejected unconditionally in shell lines for non-disabled modes.
pub(crate) const SB_SHELL_INJECTION_TOKENS: [&str; 6] = ["$(", "${", "`", ";", "\n", "\r"];

/// Shell control or redirection tokens rejected in `ReadOnly` mode.
pub(crate) const SB_READ_ONLY_SHELL_OPS: [&str; 6] = ["&&", "||", "|", ">>", ">", "<"];

/// Lowercased dangerous command substrings rejected in non-disabled modes.
pub(crate) const SB_DEFAULT_DANGEROUS_PATTERNS: [&str; 19] = [
    "rm -rf /",
    "rm -fr /",
    "rm -rf ~",
    "rm -rf $home",
    ":(){:|:&};:",
    "chmod -r 777 /",
    "chmod 777 /",
    "> /dev/sd",
    "> /dev/nvme",
    "> /dev/disk",
    "mkfs.",
    "| sh",
    "| bash",
    "| zsh",
    "|sh",
    "|bash",
    "|zsh",
    "/dev/tcp/",
    "/dev/udp/",
];

/// URL scheme prefixes recognized when extracting target hosts from network command arguments.
pub(crate) const SB_URL_SCHEMES: [&str; 6] =
    ["https://", "http://", "wss://", "ws://", "ftp://", "ssh://"];

/// macOS Seatbelt SBPL header lines establishing default-deny and minimal process/runtime access (without unscoped `mach-lookup` or `file-read-metadata`).
pub(crate) const SB_SBPL_HEADER: &str = "(version 1)\n(deny default)\n(allow process-exec process-fork)\n(allow signal (target self))\n(allow sysctl-read)\n";

/// Minimal macOS Mach services required for basic CLI tools (`sh`, `git`, `mktemp`, TLS trust) under Seatbelt.
pub(crate) const SB_SBPL_MACH_SERVICES: [&str; 6] = [
    "com.apple.system.logger",
    "com.apple.system.opendirectoryd.libinfo",
    "com.apple.bsd.dirhelper",
    "com.apple.SecurityServer",
    "com.apple.cfprefsd.daemon",
    "com.apple.cfprefsd.agent",
];

/// Additional macOS Mach services required for DNS, TLS trust, and networking when network egress is enabled under Seatbelt.
pub(crate) const SB_SBPL_NET_MACH_SERVICES: [&str; 5] = [
    "com.apple.SystemConfiguration.configd",
    "com.apple.networkd",
    "com.apple.trustd.agent",
    "com.apple.mDNSResponder",
    "com.apple.CoreServices.coreservicesd",
];

/// macOS Seatbelt rule permitting POSIX shared memory when network services are enabled.
pub(crate) const SB_SBPL_ALLOW_IPC_POSIX_SHM: &str = "(allow ipc-posix-shm*)\n";

/// macOS Seatbelt regex re-allowing non-secret `.env.example`, `.env.sample`, and `.env.template` files inside permitted roots.
pub(crate) const SB_SBPL_ALLOW_DOTENV_EXAMPLES_REGEX: &str =
    r#"(^|/)\.env\.(example|sample|template)$"#;

/// Canonical macOS `/private/tmp` directory allowed for read and write in `WorkspaceWrite`.
pub(crate) const SB_PATH_PRIVATE_TMP: &str = "/private/tmp";

/// Standard `/dev/fd` path allowed for stdio redirections under macOS Seatbelt.
pub(crate) const SB_PATH_DEV_FD: &str = "/dev/fd";

/// User-home relative toolchain cache directories writable under `WorkspaceWrite` Seatbelt profiles (credentials remain denied downstream).
pub(crate) const SB_SBPL_WRITE_HOME_TOOLCHAIN_CACHES: [&str; 4] =
    [".cargo", ".rustup", ".npm", ".cache"];

/// Baseline macOS system ancestor literal paths allowed for `file-read-metadata` traversal.
pub(crate) const SB_SBPL_META_LITERALS: [&str; 13] = [
    "/",
    "/private",
    "/private/var",
    "/private/tmp",
    "/var",
    "/tmp",
    "/etc",
    "/dev",
    "/usr",
    "/Library",
    "/System",
    "/opt",
    "/Applications",
];

/// macOS Seatbelt literal paths readable for symlink traversal and standard device nodes.
pub(crate) const SB_SBPL_READ_LITERALS: [&str; 16] = [
    "/",
    "/private",
    "/private/var",
    "/var",
    "/etc",
    "/tmp",
    "/dev",
    "/dev/null",
    "/dev/random",
    "/dev/urandom",
    "/dev/tty",
    "/dev/zero",
    "/dev/stdout",
    "/dev/stderr",
    "/dev/dtracehelper",
    "/private/var/select/sh",
];

/// macOS Seatbelt system subpaths readable for dynamic linking and OS binaries.
pub(crate) const SB_SBPL_READ_SUBPATHS: [&str; 16] = [
    "/usr",
    "/bin",
    "/sbin",
    "/System",
    "/Library/Apple",
    "/Library/Developer",
    "/Library/Preferences",
    "/Library/Frameworks",
    "/Library/Filesystems",
    "/Library/MessageTracer",
    "/Library/Security",
    "/private/etc",
    "/private/var/db",
    "/private/var/select",
    "/opt/homebrew",
    "/Applications/Xcode.app",
];

/// macOS Seatbelt user-home read-only developer toolchain subpaths (credentials remain explicitly denied downstream).
pub(crate) const SB_SBPL_READ_HOME_TOOLCHAIN_SUBPATHS: [&str; 19] = [
    ".cargo",
    ".rustup",
    ".nvm",
    ".fnm",
    ".volta",
    ".pyenv",
    ".local/bin",
    ".npm",
    ".cache",
    ".gitconfig",
    ".config/git",
    ".bun",
    ".deno",
    ".go",
    ".rbenv",
    ".asdf",
    ".mise",
    ".pnpm-store",
    ".yarn",
];

/// macOS Seatbelt literal device paths writable in all active modes.
pub(crate) const SB_SBPL_WRITE_LITERALS: [&str; 6] = [
    "/dev/null",
    "/dev/zero",
    "/dev/tty",
    "/dev/stdout",
    "/dev/stderr",
    "/dev/dtracehelper",
];

/// macOS Seatbelt rule permitting minimal terminal and dtrace `ioctl` calls.
pub(crate) const SB_SBPL_ALLOW_IOCTL: &str =
    "(allow file-ioctl (literal \"/dev/tty\") (literal \"/dev/dtracehelper\"))\n";

/// macOS Seatbelt opening clause for scoped `mach-lookup` services.
pub(crate) const SB_SBPL_ALLOW_MACH_OPEN: &str = "(allow mach-lookup\n";

/// macOS Seatbelt opening clause for scoped `file-read-metadata` ancestor literals.
pub(crate) const SB_SBPL_ALLOW_META_OPEN: &str = "(allow file-read-metadata\n";

/// macOS Seatbelt opening clause for write-only path denials (such as `.git/config`).
pub(crate) const SB_SBPL_DENY_WRITE_OPEN: &str = "(deny file-write*\n";

/// macOS Seatbelt regex denying `.env` and `.env.*` reads and writes.
pub(crate) const SB_SBPL_DENY_DOTENV_REGEX: &str = r#"(^|/)\.env(\..+)?$"#;

/// macOS Seatbelt rule denying all network traffic.
pub(crate) const SB_SBPL_NET_DENY: &str = "(deny network*)\n";

/// macOS Seatbelt rules permitting loopback-only network traffic.
pub(crate) const SB_SBPL_NET_LOOPBACK: &str =
    "(allow network* (local ip \"localhost:*\"))\n(allow network* (remote ip \"localhost:*\"))\n";

/// macOS Seatbelt rule permitting outbound and inbound network traffic.
pub(crate) const SB_SBPL_NET_ALLOW: &str = "(allow network*)\n";

/// macOS Seatbelt opening clause for permitted read paths.
pub(crate) const SB_SBPL_ALLOW_READ_OPEN: &str = "(allow file-read*\n";

/// macOS Seatbelt opening clause for permitted write paths.
pub(crate) const SB_SBPL_ALLOW_WRITE_OPEN: &str = "(allow file-write*\n";

/// macOS Seatbelt opening clause for denied read and write paths.
pub(crate) const SB_SBPL_DENY_RW_OPEN: &str = "(deny file-read* file-write*\n";

/// POSIX `/dev` path used by bubblewrap.
pub(crate) const SB_PATH_DEV: &str = "/dev";

/// POSIX `/tmp` path used by bubblewrap.
pub(crate) const SB_PATH_TMP: &str = "/tmp";

/// Linux bubblewrap read-only system directories mounted via `--ro-bind-try`.
pub(crate) const SB_BWRAP_RO_SYSTEM_DIRS: [&str; 6] =
    ["/usr", "/bin", "/sbin", "/lib", "/lib64", "/etc"];

/// Bubblewrap CLI flags isolating user, PID, IPC, and UTS namespaces, dropping all capabilities, and binding lifetime to parent (environment is sanitized via `Command::env_clear` + `envs` rather than `--setenv` to keep values out of `/proc/<pid>/cmdline`).
pub(crate) const SB_BWRAP_BASE_FLAGS: [&str; 8] = [
    "--unshare-user",
    "--unshare-pid",
    "--unshare-ipc",
    "--unshare-uts",
    "--cap-drop",
    "ALL",
    "--die-with-parent",
    "--new-session",
];

/// Bubblewrap CLI flag isolating the network namespace.
pub(crate) const SB_BWRAP_UNSHARE_NET: &str = "--unshare-net";

/// Bubblewrap CLI flag binding a path read-only when present.
pub(crate) const SB_BWRAP_RO_BIND_TRY: &str = "--ro-bind-try";

/// Bubblewrap CLI flag binding a path read-only.
pub(crate) const SB_BWRAP_RO_BIND: &str = "--ro-bind";

/// Bubblewrap CLI flag binding a path read-write.
pub(crate) const SB_BWRAP_BIND: &str = "--bind";

/// Bubblewrap CLI flag binding a path read-write when present.
pub(crate) const SB_BWRAP_BIND_TRY: &str = "--bind-try";

/// Bubblewrap CLI flag mounting a minimal `/dev`.
pub(crate) const SB_BWRAP_DEV: &str = "--dev";

/// Bubblewrap CLI flag mounting `/proc`.
pub(crate) const SB_BWRAP_PROC: &str = "--proc";

/// Bubblewrap CLI flag mounting an ephemeral tmpfs.
pub(crate) const SB_BWRAP_TMPFS: &str = "--tmpfs";

/// Bubblewrap CLI flag setting the child working directory.
pub(crate) const SB_BWRAP_CHDIR: &str = "--chdir";

/// Linux `/proc` mount target.
pub(crate) const SB_PATH_PROC: &str = "/proc";

/// Linux `/dev/null` path used to mask denied files inside bubblewrap.
pub(crate) const SB_PATH_DEV_NULL: &str = "/dev/null";

/// Windows executable suffix stripped when normalizing command basenames.
pub(crate) const SB_EXE_SUFFIX: &str = ".exe";

/// PowerShell inline command flag.
pub(crate) const SB_PWSH_COMMAND_FLAG: &str = "-command";

/// PowerShell executable alias stripped/matched during wrapper inspection.
pub(crate) const SB_PWSH_BIN: &str = "pwsh";

/// `SandboxPolicy` validation flag forbidding `eval` shell execution.
pub(crate) const SB_SHELL_EVAL_PREFIX: &str = "eval";

/// `SandboxPolicy` validation flag forbidding `exec` shell replacement.
pub(crate) const SB_SHELL_EXEC_PREFIX: &str = "exec";

/// Windows `taskkill` PID flag.
#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
pub(crate) const SB_TASKKILL_PID: &str = "/PID";
