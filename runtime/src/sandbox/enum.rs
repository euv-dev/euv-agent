use super::*;

/// Operating posture governing filesystem, command, environment, and OS confinement rules.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum SandboxMode {
    /// Permits reading approved paths and running non-mutating commands only; denies all writes.
    ReadOnly,
    /// Default posture permitting reads and writes strictly inside the workspace and explicit roots.
    #[default]
    WorkspaceWrite,
    /// Strictest active posture requiring an explicit command allowlist, forbidding shells and network egress.
    Restricted,
    /// Unrestricted access requiring explicit `full_access_confirmed = true` (fails closed otherwise).
    FullAccess,
    /// Disables confinement guards only when `disabled_override = true` (fails closed otherwise).
    Disabled,
}

/// Outbound network egress restriction enforced by the sandbox policy and OS backends where supported.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum SandboxNetworkPolicy {
    /// Denies all outbound and inbound network access (default).
    #[default]
    DenyAll,
    /// Allows loopback (`localhost`, `127.0.0.1`, `::1`) communication only.
    LoopbackOnly,
    /// Permits exact hostnames or `*.domain` wildcard suffixes listed in the vector.
    AllowHosts(Vec<String>),
    /// Permits unrestricted network egress.
    AllowAll,
}

/// Concrete host backend used to enforce or guard sandboxed command execution.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum SandboxBackend {
    /// macOS Seatbelt (`/usr/bin/sandbox-exec`) with a generated SBPL profile.
    MacosSeatbelt,
    /// Linux bubblewrap (`bwrap`) with user/PID/IPC/UTS/mount namespaces.
    LinuxBubblewrap,
    /// Linux `unshare` paired with `prlimit` process resource limits.
    LinuxUnsharePrlimit,
    /// Linux `prlimit` process resource limits without namespace isolation.
    LinuxPrlimit,
    /// Windows restricted environment, isolated process group, and policy validation.
    WindowsRestricted,
    /// Mobile OS app-container path jail that explicitly denies local shell/process execution.
    AppContainer,
    /// WebAssembly policy-only path jail that explicitly denies local process execution.
    WasmPolicyOnly,
    /// Policy-level validation without an OS-native isolation wrapper.
    #[default]
    PolicyOnly,
    /// Unrecognized host target that denies local process execution fail-closed.
    Unsupported,
}

/// Honest classification of the strongest isolation boundary actually enforced by a backend.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum SandboxIsolationLevel {
    /// Kernel-level namespace and mount container isolation (e.g., Linux `bwrap`).
    OsKernelContainer,
    /// Kernel-enforced mandatory access profile (e.g., macOS Seatbelt).
    OsProfile,
    /// Process-level resource limits or partial user/network unsharing without mount isolation.
    ProcessRlimit,
    /// Userspace policy validation, canonical path confinement, and environment scrubbing only.
    PolicyOnly,
    /// No isolation boundary enforced (e.g., unsupported target or explicitly disabled override).
    #[default]
    None,
}

/// Filesystem operation category checked against sandbox path confinement rules.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum SandboxAccessKind {
    /// Read-only access to an existing or planned path.
    #[default]
    Read,
    /// Creation, modification, or deletion of a path.
    Write,
    /// Execution of a path as a program.
    Execute,
}

/// Binary outcome emitted by every sandbox policy evaluation.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum SandboxVerdict {
    /// The evaluated path or command passed every active sandbox check.
    Allow,
    /// The evaluated path or command was rejected fail-closed.
    #[default]
    Deny,
}

/// Owned path component token used by the symlink-aware canonicalizer across all targets.
#[derive(Clone, Debug)]
pub(crate) enum PathToken {
    /// Platform-specific path prefix (such as a Windows drive letter).
    Prefix(PathBuf),
    /// Platform-specific root directory separator.
    Root(PathBuf),
    /// Parent directory traversal marker (`..`).
    Parent,
    /// Normal single path segment.
    Normal(PathBuf),
}
