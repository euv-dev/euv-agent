use super::*;

/// Formatting and parsing helpers for [`SandboxMode`].
impl SandboxMode {
    /// Returns the canonical snake_case identifier for this mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical mode string.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ReadOnly => SB_MODE_READ_ONLY,
            Self::WorkspaceWrite => SB_MODE_WORKSPACE_WRITE,
            Self::Restricted => SB_MODE_RESTRICTED,
            Self::FullAccess => SB_MODE_FULL_ACCESS,
            Self::Disabled => SB_MODE_DISABLED,
        }
    }

    /// Parses a user-supplied mode label (such as from `/sandbox mode <name>`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Case-insensitive mode name or alias.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed mode when recognized.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        let lower: String = raw.trim().to_ascii_lowercase();
        let text: &str = lower.as_str();
        if SB_MODE_ALIASES_RO.contains(&text) {
            Some(Self::ReadOnly)
        } else if SB_MODE_ALIASES_WW.contains(&text) {
            Some(Self::WorkspaceWrite)
        } else if SB_MODE_ALIASES_RES.contains(&text) {
            Some(Self::Restricted)
        } else if SB_MODE_ALIASES_FULL.contains(&text) {
            Some(Self::FullAccess)
        } else if SB_MODE_ALIASES_DIS.contains(&text) {
            Some(Self::Disabled)
        } else {
            None
        }
    }
}

/// Matching and labeling helpers for [`SandboxNetworkPolicy`].
impl SandboxNetworkPolicy {
    /// Returns a concise snake_case label describing this egress policy variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Policy variant label.
    #[must_use]
    pub fn as_label(&self) -> &'static str {
        match self {
            Self::DenyAll => SB_NET_DENY_ALL,
            Self::LoopbackOnly => SB_NET_LOOPBACK_ONLY,
            Self::AllowHosts(_) => SB_NET_ALLOW_HOSTS,
            Self::AllowAll => SB_NET_ALLOW_ALL,
        }
    }

    /// Evaluates whether outbound connections to `host` are allowed by this policy.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target hostname or IP literal (without port or scheme).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `host` is non-empty and permitted.
    #[must_use]
    pub fn allows_host(&self, host: &str) -> bool {
        let normalized: String = host.trim().to_ascii_lowercase();
        if normalized.is_empty() {
            return false;
        }
        match self {
            Self::DenyAll => false,
            Self::LoopbackOnly => SB_LOOPBACK_HOSTS.contains(&normalized.as_str()),
            Self::AllowAll => true,
            Self::AllowHosts(allowed) => allowed.iter().any(|entry: &String| {
                let pat: String = entry.trim().to_ascii_lowercase();
                if let Some(suffix) = pat.strip_prefix("*.") {
                    normalized.len() > suffix.len() + 1
                        && normalized.ends_with(suffix)
                        && normalized.as_bytes()[normalized.len() - suffix.len() - 1] == SB_DOT_BYTE
                } else {
                    !pat.is_empty() && normalized == pat
                }
            }),
        }
    }
}

/// Capability and metadata helpers for [`SandboxBackend`].
impl SandboxBackend {
    /// Returns the canonical snake_case identifier for this backend.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Backend identifier.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::MacosSeatbelt => SB_BACK_SEATBELT,
            Self::LinuxBubblewrap => SB_BACK_BWRAP,
            Self::LinuxUnsharePrlimit => SB_BACK_UNSHARE_PRLIMIT,
            Self::LinuxPrlimit => SB_BACK_PRLIMIT,
            Self::WindowsRestricted => SB_BACK_WINDOWS,
            Self::AppContainer => SB_BACK_APP_CONTAINER,
            Self::WasmPolicyOnly => SB_BACK_WASM,
            Self::PolicyOnly => SB_BACK_POLICY_ONLY,
            Self::Unsupported => SB_BACK_UNSUPPORTED,
        }
    }

    /// Returns the honest [`SandboxIsolationLevel`] guaranteed by this backend.
    ///
    /// # Returns
    ///
    /// - `SandboxIsolationLevel` - Isolation boundary level.
    #[must_use]
    pub fn isolation_level(&self) -> SandboxIsolationLevel {
        match self {
            Self::LinuxBubblewrap => SandboxIsolationLevel::OsKernelContainer,
            Self::MacosSeatbelt => SandboxIsolationLevel::OsProfile,
            Self::LinuxUnsharePrlimit | Self::LinuxPrlimit => SandboxIsolationLevel::ProcessRlimit,
            Self::WindowsRestricted
            | Self::AppContainer
            | Self::WasmPolicyOnly
            | Self::PolicyOnly => SandboxIsolationLevel::PolicyOnly,
            Self::Unsupported => SandboxIsolationLevel::None,
        }
    }

    /// Reports whether this backend permits spawning local OS subprocesses.
    ///
    /// # Returns
    ///
    /// - `bool` - `false` on mobile app containers, WebAssembly, and unsupported platforms.
    #[must_use]
    pub fn supports_local_exec(&self) -> bool {
        !matches!(
            self,
            Self::AppContainer | Self::WasmPolicyOnly | Self::Unsupported
        )
    }
}

/// Helpers for [`SandboxIsolationLevel`].
impl SandboxIsolationLevel {
    /// Returns the canonical snake_case label for this isolation level.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Isolation level label.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::OsKernelContainer => SB_ISO_CONTAINER,
            Self::OsProfile => SB_ISO_PROFILE,
            Self::ProcessRlimit => SB_ISO_RLIMIT,
            Self::PolicyOnly => SB_ISO_POLICY_ONLY,
            Self::None => SB_ISO_NONE,
        }
    }

    /// Reports whether the OS kernel enforces this isolation boundary.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `OsKernelContainer` and `OsProfile`.
    #[must_use]
    pub fn is_os_enforced(&self) -> bool {
        matches!(self, Self::OsKernelContainer | Self::OsProfile)
    }
}

/// Helpers for [`SandboxAccessKind`].
impl SandboxAccessKind {
    /// Returns the canonical lowercase label for this access kind.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Access label.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Read => SB_ACCESS_READ,
            Self::Write => SB_ACCESS_WRITE,
            Self::Execute => SB_ACCESS_EXECUTE,
        }
    }
}

/// Helpers for [`SandboxVerdict`].
impl SandboxVerdict {
    /// Returns the canonical lowercase label for this verdict.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Verdict label.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Allow => SB_VERDICT_ALLOW,
            Self::Deny => SB_VERDICT_DENY,
        }
    }

    /// Reports whether this verdict is [`SandboxVerdict::Allow`].
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when allowed.
    #[must_use]
    pub fn is_allowed(&self) -> bool {
        matches!(self, Self::Allow)
    }
}

/// Default conservative resource ceilings for [`SandboxResourceLimits`].
impl Default for SandboxResourceLimits {
    /// Builds default sandbox resource limits.
    ///
    /// # Returns
    ///
    /// - `Self` - Conservative default limits.
    fn default() -> Self {
        Self {
            timeout_ms: SANDBOX_DEFAULT_TIMEOUT_MS,
            max_stdout_bytes: SANDBOX_DEFAULT_MAX_STDOUT_BYTES,
            max_stderr_bytes: SANDBOX_DEFAULT_MAX_STDERR_BYTES,
            max_memory_mb: SANDBOX_DEFAULT_MAX_MEMORY_MB,
            max_cpu_secs: SANDBOX_DEFAULT_MAX_CPU_SECS,
            max_open_files: SANDBOX_DEFAULT_MAX_OPEN_FILES,
            max_procs: SANDBOX_DEFAULT_MAX_PROCS,
        }
    }
}

/// Default fail-closed `WorkspaceWrite` policy constructor for [`SandboxPolicy`].
impl Default for SandboxPolicy {
    /// Builds a default [`SandboxMode::WorkspaceWrite`] policy rooted at `.`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default sandbox policy.
    fn default() -> Self {
        Self::workspace_write(PathBuf::from("."))
    }
}

/// Preset constructors and effective-policy helpers for [`SandboxPolicy`].
impl SandboxPolicy {
    /// Creates a default fail-closed [`SandboxMode::WorkspaceWrite`] policy for `workspace_root`.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Workspace root directory.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured `WorkspaceWrite` policy.
    #[must_use]
    pub fn workspace_write(workspace_root: PathBuf) -> Self {
        Self {
            mode: SandboxMode::WorkspaceWrite,
            full_access_confirmed: false,
            disabled_override: false,
            require_os_isolation: default_require_os_isolation(),
            enforce_sensitive_defaults: true,
            workspace_root,
            allowed_read_paths: Vec::new(),
            allowed_write_paths: Vec::new(),
            denied_paths: Vec::new(),
            allowed_commands: Vec::new(),
            denied_commands: to_owned_list(&SB_DEFAULT_DENIED_COMMANDS),
            denied_patterns: Vec::new(),
            network: SandboxNetworkPolicy::AllowAll,
            allowed_env_vars: to_owned_list(&SB_DEFAULT_ALLOWED_ENV_VARS),
            secret_env_suffixes: to_owned_list(&SB_DEFAULT_SECRET_SUFFIXES),
            extra_env: BTreeMap::new(),
            limits: SandboxResourceLimits::default(),
            audit_capacity: SANDBOX_DEFAULT_AUDIT_CAPACITY,
        }
    }

    /// Creates a [`SandboxMode::ReadOnly`] policy denying all writes and network egress by default.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Workspace root directory.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured `ReadOnly` policy.
    #[must_use]
    pub fn read_only(workspace_root: PathBuf) -> Self {
        let mut policy: Self = Self::workspace_write(workspace_root);
        let _: &mut Self = policy.set_mode(SandboxMode::ReadOnly);
        let _: &mut Self = policy.set_network(SandboxNetworkPolicy::DenyAll);
        policy
    }

    /// Creates a [`SandboxMode::Restricted`] policy accepting only explicitly listed command names.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Workspace root directory.
    /// - `Vec<String>` - Allowed command basenames (empty fails closed).
    ///
    /// # Returns
    ///
    /// - `Self` - Configured `Restricted` policy.
    #[must_use]
    pub fn restricted(workspace_root: PathBuf, allowed_commands: Vec<String>) -> Self {
        let mut policy: Self = Self::workspace_write(workspace_root);
        let _: &mut Self = policy.set_mode(SandboxMode::Restricted);
        let _: &mut Self = policy.set_network(SandboxNetworkPolicy::DenyAll);
        let _: &mut Self = policy.set_allowed_commands(allowed_commands);
        policy
    }

    /// Creates an explicitly confirmed [`SandboxMode::FullAccess`] policy.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Workspace root directory.
    ///
    /// # Returns
    ///
    /// - `Self` - Confirmed `FullAccess` policy.
    #[must_use]
    pub fn full_access_confirmed(workspace_root: PathBuf) -> Self {
        let mut policy: Self = Self::workspace_write(workspace_root);
        let _: &mut Self = policy.set_mode(SandboxMode::FullAccess);
        let _: &mut Self = policy.set_full_access_confirmed(true);
        let _: &mut Self = policy.set_require_os_isolation(false);
        let _: &mut Self = policy.set_enforce_sensitive_defaults(false);
        let _: &mut Self = policy.set_denied_commands(Vec::new());
        let _: &mut Self = policy.set_network(SandboxNetworkPolicy::AllowAll);
        policy
    }

    /// Creates an explicitly overridden [`SandboxMode::Disabled`] policy.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Workspace root directory.
    ///
    /// # Returns
    ///
    /// - `Self` - Overridden `Disabled` policy.
    #[must_use]
    pub fn disabled_with_override(workspace_root: PathBuf) -> Self {
        let mut policy: Self = Self::workspace_write(workspace_root);
        let _: &mut Self = policy.set_mode(SandboxMode::Disabled);
        let _: &mut Self = policy.set_disabled_override(true);
        let _: &mut Self = policy.set_require_os_isolation(false);
        let _: &mut Self = policy.set_enforce_sensitive_defaults(false);
        let _: &mut Self = policy.set_denied_commands(Vec::new());
        let _: &mut Self = policy.set_network(SandboxNetworkPolicy::AllowAll);
        policy
    }

    /// Returns `true` when this policy represents confirmed unrestricted execution (`FullAccess` confirmed or `Disabled` overridden).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when confinement checks and OS wrappers are explicitly bypassed.
    #[must_use]
    pub fn is_unrestricted(&self) -> bool {
        (self.get_mode() == SandboxMode::Disabled && self.get_disabled_override())
            || (self.get_mode() == SandboxMode::FullAccess && self.get_full_access_confirmed())
    }

    /// Returns the effective network egress policy (forced to `DenyAll` in [`SandboxMode::Restricted`]).
    ///
    /// # Returns
    ///
    /// - `SandboxNetworkPolicy` - Effective egress policy.
    #[must_use]
    pub fn effective_network(&self) -> SandboxNetworkPolicy {
        if self.get_mode() == SandboxMode::Restricted {
            SandboxNetworkPolicy::DenyAll
        } else {
            self.get_network().clone()
        }
    }

    /// Verifies whether the active mode's explicit opt-in confirmation flags are satisfied.
    ///
    /// # Returns
    ///
    /// - `Option<&'static str>` - Error message when a required confirmation flag is missing.
    #[must_use]
    fn missing_override_reason(&self) -> Option<&'static str> {
        if self.get_mode() == SandboxMode::FullAccess && !self.get_full_access_confirmed() {
            Some(SB_ERR_FULL_CONFIRM)
        } else if self.get_mode() == SandboxMode::Disabled && !self.get_disabled_override() {
            Some(SB_ERR_DISABLED_OVERRIDE)
        } else {
            None
        }
    }
}

/// Host capability probing and safe optional accessors for [`SandboxCapabilities`].
impl SandboxCapabilities {
    /// Probes the current host platform and available OS-native sandbox wrapper binaries.
    ///
    /// # Returns
    ///
    /// - `Self` - Detected capabilities with honest isolation-level reporting.
    #[must_use]
    pub fn probe() -> Self {
        let platform: String = current_platform_name().to_string();
        let has_seatbelt: bool = {
            #[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
            {
                Path::new(SB_BIN_SEATBELT).is_file()
            }
            #[cfg(not(all(not(target_arch = "wasm32"), target_os = "macos")))]
            {
                false
            }
        };
        #[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
        let (bwrap_path, unshare_path, prlimit_path): (
            Option<PathBuf>,
            Option<PathBuf>,
            Option<PathBuf>,
        ) = (
            find_linux_binary(SB_BIN_BWRAP),
            find_linux_binary(SB_BIN_UNSHARE),
            find_linux_binary(SB_BIN_PRLIMIT),
        );
        #[cfg(not(all(not(target_arch = "wasm32"), target_os = "linux")))]
        let (bwrap_path, unshare_path, prlimit_path): (
            Option<PathBuf>,
            Option<PathBuf>,
            Option<PathBuf>,
        ) = (None, None, None);
        Self::from_probe_flags(
            platform,
            has_seatbelt,
            bwrap_path,
            unshare_path,
            prlimit_path,
        )
    }

    /// Deterministically resolves backend selection and notes from supplied probe flags.
    ///
    /// # Arguments
    ///
    /// - `String` - Normalized platform identifier.
    /// - `bool` - Whether macOS `/usr/bin/sandbox-exec` is present.
    /// - `Option<PathBuf>` - Detected `bwrap` binary path.
    /// - `Option<PathBuf>` - Detected `unshare` binary path.
    /// - `Option<PathBuf>` - Detected `prlimit` binary path.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed capability report.
    #[must_use]
    pub fn from_probe_flags(
        platform: String,
        has_seatbelt: bool,
        bwrap_binary: Option<PathBuf>,
        unshare_binary: Option<PathBuf>,
        prlimit_binary: Option<PathBuf>,
    ) -> Self {
        let has_bwrap: bool = bwrap_binary.is_some();
        let has_unshare: bool = unshare_binary.is_some();
        let has_prlimit: bool = prlimit_binary.is_some();
        let (backend, backend_binary, fs_iso, net_iso, rlimits, note): (
            SandboxBackend,
            Option<PathBuf>,
            bool,
            bool,
            bool,
            &'static str,
        ) = match platform.as_str() {
            SB_PLAT_MACOS if has_seatbelt => (
                SandboxBackend::MacosSeatbelt,
                Some(PathBuf::from(SB_BIN_SEATBELT)),
                true,
                true,
                false,
                SB_NOTE_MACOS_SEATBELT,
            ),
            SB_PLAT_MACOS => (
                SandboxBackend::PolicyOnly,
                None,
                false,
                false,
                false,
                SB_NOTE_MACOS_MISSING,
            ),
            SB_PLAT_LINUX if has_bwrap => (
                SandboxBackend::LinuxBubblewrap,
                bwrap_binary.clone(),
                true,
                true,
                has_prlimit,
                SB_NOTE_LINUX_BWRAP,
            ),
            SB_PLAT_LINUX if has_unshare && has_prlimit => (
                SandboxBackend::LinuxUnsharePrlimit,
                unshare_binary.clone(),
                false,
                true,
                true,
                SB_NOTE_LINUX_UNSHARE,
            ),
            SB_PLAT_LINUX if has_prlimit => (
                SandboxBackend::LinuxPrlimit,
                prlimit_binary.clone(),
                false,
                false,
                true,
                SB_NOTE_LINUX_PRLIMIT,
            ),
            SB_PLAT_LINUX => (
                SandboxBackend::PolicyOnly,
                None,
                false,
                false,
                false,
                SB_NOTE_LINUX_POLICY,
            ),
            SB_PLAT_WINDOWS => (
                SandboxBackend::WindowsRestricted,
                None,
                false,
                false,
                false,
                SB_NOTE_WINDOWS,
            ),
            SB_PLAT_ANDROID | SB_PLAT_IOS => (
                SandboxBackend::AppContainer,
                None,
                false,
                false,
                false,
                SB_NOTE_APP_CONTAINER,
            ),
            SB_PLAT_WASM32 => (
                SandboxBackend::WasmPolicyOnly,
                None,
                false,
                false,
                false,
                SB_NOTE_WASM,
            ),
            _ => (
                SandboxBackend::Unsupported,
                None,
                false,
                false,
                false,
                SB_NOTE_UNSUPPORTED,
            ),
        };
        Self {
            platform,
            backend,
            isolation_level: backend.isolation_level(),
            supports_local_exec: backend.supports_local_exec(),
            supports_filesystem_isolation: fs_iso,
            supports_network_isolation: net_iso,
            supports_rlimits: rlimits,
            has_seatbelt,
            has_bwrap,
            has_unshare,
            has_prlimit,
            backend_binary,
            bwrap_binary,
            unshare_binary,
            prlimit_binary,
            notes: vec![note.to_string()],
        }
    }

    /// Returns the resolved primary backend wrapper executable path when present.
    ///
    /// # Returns
    ///
    /// - `Option<&Path>` - Wrapper executable path.
    #[must_use]
    pub fn try_get_backend_binary(&self) -> Option<&Path> {
        let Self { backend_binary, .. } = self;
        backend_binary.as_deref()
    }

    /// Returns the resolved `bwrap` binary path or its bare default name.
    ///
    /// # Returns
    ///
    /// - `String` - Executable path or `bwrap`.
    #[must_use]
    fn bwrap_program(&self) -> String {
        let Self { bwrap_binary, .. } = self;
        bwrap_binary
            .as_ref()
            .map(|p: &PathBuf| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| SB_BIN_BWRAP.to_string())
    }

    /// Returns the resolved `unshare` binary path or its bare default name.
    ///
    /// # Returns
    ///
    /// - `String` - Executable path or `unshare`.
    #[must_use]
    fn unshare_program(&self) -> String {
        let Self { unshare_binary, .. } = self;
        unshare_binary
            .as_ref()
            .map(|p: &PathBuf| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| SB_BIN_UNSHARE.to_string())
    }

    /// Returns the resolved `prlimit` binary path or its bare default name.
    ///
    /// # Returns
    ///
    /// - `String` - Executable path or `prlimit`.
    #[must_use]
    fn prlimit_program(&self) -> String {
        let Self { prlimit_binary, .. } = self;
        prlimit_binary
            .as_ref()
            .map(|p: &PathBuf| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| SB_BIN_PRLIMIT.to_string())
    }
}

/// Verdict helpers and safe optional accessors for [`SandboxDecision`].
impl SandboxDecision {
    /// Builds an `Allow` decision tagged with the active backend metadata.
    ///
    /// # Arguments
    ///
    /// - `SandboxBackend` - Active backend.
    /// - `Option<PathBuf>` - Optional canonicalized target path.
    /// - `Vec<String>` - Advisory warning strings.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed allow decision.
    #[must_use]
    fn allow(
        backend: SandboxBackend,
        resolved_path: Option<PathBuf>,
        warnings: Vec<String>,
    ) -> Self {
        Self {
            verdict: SandboxVerdict::Allow,
            rule: SB_RULE_OK.to_string(),
            reason: SB_MSG_ALLOWED.to_string(),
            resolved_path,
            warnings,
            backend,
            isolation_level: backend.isolation_level(),
        }
    }

    /// Builds a `Deny` decision tagged with a machine-readable rule code and reason.
    ///
    /// # Arguments
    ///
    /// - `SandboxBackend` - Active backend.
    /// - `&str` - Machine-readable rule identifier.
    /// - `String` - Human-readable denial reason.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed deny decision.
    #[must_use]
    pub(crate) fn deny(backend: SandboxBackend, rule: &str, reason: String) -> Self {
        Self {
            verdict: SandboxVerdict::Deny,
            rule: rule.to_string(),
            reason,
            resolved_path: None,
            warnings: Vec::new(),
            backend,
            isolation_level: backend.isolation_level(),
        }
    }

    /// Reports whether this decision allows the evaluated operation.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `verdict` is [`SandboxVerdict::Allow`].
    #[must_use]
    pub fn is_allowed(&self) -> bool {
        self.get_verdict().is_allowed()
    }

    /// Returns the canonicalized target path when resolution succeeded.
    ///
    /// # Returns
    ///
    /// - `Option<&Path>` - Resolved canonical path.
    #[must_use]
    pub fn try_get_resolved_path(&self) -> Option<&Path> {
        let Self { resolved_path, .. } = self;
        resolved_path.as_deref()
    }
}

/// Safe optional accessors for [`SandboxAuditEntry`].
impl SandboxAuditEntry {
    /// Returns the recorded exit code for an executed command entry.
    ///
    /// # Returns
    ///
    /// - `Option<i32>` - Exit code when present.
    #[must_use]
    pub fn try_get_exit_code(&self) -> Option<i32> {
        let Self { exit_code, .. } = self;
        *exit_code
    }
}

/// Constructors and safe optional accessors for [`SandboxCommandRequest`].
impl SandboxCommandRequest {
    /// Creates a direct-execution request avoiding any intermediate shell interpreter.
    ///
    /// # Arguments
    ///
    /// - `String` - Executable binary name or path.
    /// - `Vec<String>` - Explicit argument list.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed direct command request.
    #[must_use]
    pub fn program(program: String, args: Vec<String>) -> Self {
        Self {
            program,
            args,
            use_shell: false,
            cwd: None,
            env_overrides: BTreeMap::new(),
            timeout_override_ms: None,
            read_paths: Vec::new(),
            write_paths: Vec::new(),
        }
    }

    /// Creates a shell-command request validated against injection tokens and dangerous patterns.
    ///
    /// # Arguments
    ///
    /// - `String` - Raw shell command line.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed shell command request.
    #[must_use]
    pub fn shell(command_line: String) -> Self {
        Self {
            program: command_line,
            args: Vec::new(),
            use_shell: true,
            cwd: None,
            env_overrides: BTreeMap::new(),
            timeout_override_ms: None,
            read_paths: Vec::new(),
            write_paths: Vec::new(),
        }
    }

    /// Returns the explicit working directory override when specified.
    ///
    /// # Returns
    ///
    /// - `Option<&Path>` - Configured working directory.
    #[must_use]
    pub fn try_get_cwd(&self) -> Option<&Path> {
        let Self { cwd, .. } = self;
        cwd.as_deref()
    }

    /// Returns the explicit timeout override in milliseconds when specified.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Configured timeout override in milliseconds.
    #[must_use]
    pub fn try_get_timeout_override_ms(&self) -> Option<u64> {
        let Self {
            timeout_override_ms,
            ..
        } = self;
        *timeout_override_ms
    }

    /// Formats a concise human-readable target label for audit logs.
    ///
    /// # Returns
    ///
    /// - `String` - Concise command target description.
    #[must_use]
    fn audit_target(&self) -> String {
        if self.get_use_shell() || self.get_args().is_empty() {
            self.get_program().trim().to_string()
        } else {
            format!(
                "{} {}",
                self.get_program().trim(),
                self.get_args().join(" ")
            )
        }
    }
}

/// Safe optional accessors for [`SandboxCommandPlan`].
impl SandboxCommandPlan {
    /// Returns the generated macOS Seatbelt SBPL profile text when targeting `MacosSeatbelt`.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - SBPL profile contents.
    #[must_use]
    pub fn try_get_seatbelt_profile(&self) -> Option<&str> {
        let Self {
            seatbelt_profile, ..
        } = self;
        seatbelt_profile.as_deref()
    }
}

/// Public policy evaluation, backend planning, execution, and audit API for [`SandboxEngine`].
impl SandboxEngine {
    /// Creates a new [`SandboxEngine`] by probing the current host's sandbox capabilities.
    ///
    /// # Arguments
    ///
    /// - `SandboxPolicy` - Initial sandbox policy.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized sandbox engine.
    #[must_use]
    pub fn new(policy: SandboxPolicy) -> Self {
        Self::with_capabilities(policy, SandboxCapabilities::probe())
    }

    /// Creates a new [`SandboxEngine`] using caller-supplied [`SandboxCapabilities`].
    ///
    /// # Arguments
    ///
    /// - `SandboxPolicy` - Initial sandbox policy.
    /// - `SandboxCapabilities` - Pre-probed or deterministic capability snapshot.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized sandbox engine.
    #[must_use]
    pub fn with_capabilities(policy: SandboxPolicy, capabilities: SandboxCapabilities) -> Self {
        let state: SandboxEngineState = SandboxEngineState {
            policy,
            capabilities,
            audit: VecDeque::new(),
            next_seq: 1,
            total_allowed: 0,
            total_denied: 0,
        };
        Self {
            inner: Arc::new(RwLock::new(state)),
        }
    }

    /// Returns a cloned snapshot of the active [`SandboxPolicy`].
    ///
    /// # Returns
    ///
    /// - `SandboxPolicy` - Active policy copy.
    #[must_use]
    pub fn policy(&self) -> SandboxPolicy {
        let Self { inner } = self;
        let guard: RwLockReadGuard<'_, SandboxEngineState> = safe_rwlock_read(inner);
        guard.policy.clone()
    }

    /// Returns a cloned snapshot of the active [`SandboxCapabilities`].
    ///
    /// # Returns
    ///
    /// - `SandboxCapabilities` - Active capabilities copy.
    #[must_use]
    pub fn capabilities(&self) -> SandboxCapabilities {
        let Self { inner } = self;
        let guard: RwLockReadGuard<'_, SandboxEngineState> = safe_rwlock_read(inner);
        guard.capabilities.clone()
    }

    /// Updates only the active `workspace_root` on the current policy while preserving all other confinement rules.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Replacement workspace root directory.
    pub fn sync_workspace_root(&self, root: &Path) {
        let mut next_policy: SandboxPolicy = self.policy();
        let _: &mut SandboxPolicy = next_policy.set_workspace_root(root.to_path_buf());
        self.set_policy(next_policy);
    }

    /// Replaces the active sandbox policy, trims the audit buffer if needed, and records an audit event.
    ///
    /// # Arguments
    ///
    /// - `SandboxPolicy` - Replacement policy.
    pub fn set_policy(&self, policy: SandboxPolicy) {
        let Self { inner } = self;
        let mut guard: RwLockWriteGuard<'_, SandboxEngineState> = safe_rwlock_write(inner);
        let backend: SandboxBackend = guard.capabilities.get_backend();
        guard.policy = policy;
        let decision: SandboxDecision = SandboxDecision {
            verdict: SandboxVerdict::Allow,
            rule: SB_RULE_OK.to_string(),
            reason: SB_MSG_POLICY_UPDATED.to_string(),
            resolved_path: None,
            warnings: Vec::new(),
            backend,
            isolation_level: backend.isolation_level(),
        };
        Self::record_audit_locked(
            &mut guard,
            SB_ACT_POLICY_UPDATE,
            SB_TARGET_POLICY,
            &decision,
            None,
            0,
            false,
        );
    }

    /// Returns a point-in-time [`SandboxStatusSnapshot`] with up to `max_audit` recent entries.
    ///
    /// # Arguments
    ///
    /// - `usize` - Maximum number of recent audit entries to include.
    ///
    /// # Returns
    ///
    /// - `SandboxStatusSnapshot` - Snapshot of policy, capabilities, counters, and audit tail.
    #[must_use]
    pub fn status(&self, max_audit: usize) -> SandboxStatusSnapshot {
        let Self { inner } = self;
        let guard: RwLockReadGuard<'_, SandboxEngineState> = safe_rwlock_read(inner);
        let recent_audit: Vec<SandboxAuditEntry> = Self::tail_audit(&guard.audit, max_audit);
        SandboxStatusSnapshot {
            policy: guard.policy.clone(),
            capabilities: guard.capabilities.clone(),
            recent_audit,
            total_allowed: guard.total_allowed,
            total_denied: guard.total_denied,
        }
    }

    /// Returns up to `limit` most recent audit entries in ascending sequence order.
    ///
    /// # Arguments
    ///
    /// - `usize` - Maximum number of entries returned.
    ///
    /// # Returns
    ///
    /// - `Vec<SandboxAuditEntry>` - Recent audit entries.
    #[must_use]
    pub fn recent_audit(&self, limit: usize) -> Vec<SandboxAuditEntry> {
        let Self { inner } = self;
        let guard: RwLockReadGuard<'_, SandboxEngineState> = safe_rwlock_read(inner);
        Self::tail_audit(&guard.audit, limit)
    }

    /// Clears all buffered audit entries without resetting cumulative counters.
    pub fn clear_audit(&self) {
        let Self { inner } = self;
        let mut guard: RwLockWriteGuard<'_, SandboxEngineState> = safe_rwlock_write(inner);
        guard.audit.clear();
    }

    /// Formats a concise one-line status summary suitable for `/sandbox` slash command output.
    ///
    /// # Returns
    ///
    /// - `String` - Human-readable summary containing mode, backend, isolation, network, and counts.
    #[must_use]
    pub fn format_status_summary(&self) -> String {
        let snap: SandboxStatusSnapshot = self.status(0);
        format!(
            "Sandbox: mode={} backend={} isolation={} network={} exec={} allowed={} denied={}",
            snap.get_policy().get_mode().as_str(),
            snap.get_capabilities().get_backend().as_str(),
            snap.get_capabilities().get_isolation_level().as_str(),
            snap.get_policy().effective_network().as_label(),
            snap.get_capabilities().get_supports_local_exec(),
            snap.get_total_allowed(),
            snap.get_total_denied()
        )
    }

    /// Resolves `raw` relative to `base`, expanding symlinks including nonexistent leaves and rejecting NUL bytes or loops.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Base directory for relative paths.
    /// - `&Path` - Candidate path to canonicalize.
    ///
    /// # Returns
    ///
    /// - `Result<PathBuf, String>` - Canonicalized path or validation error.
    pub fn canonicalize_path(base: &Path, raw: &Path) -> Result<PathBuf, String> {
        canonicalize_with_leaf(base, raw)
    }

    /// Escapes `raw` for safe placement inside a double-quoted macOS Seatbelt SBPL string literal.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw string content.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - Escaped SBPL content or error when a NUL byte is present.
    pub fn escape_sbpl_string(raw: &str) -> Result<String, String> {
        escape_sbpl_literal(raw)
    }

    /// Truncates `bytes` to at most `max_bytes` without splitting a trailing multi-byte UTF-8 sequence.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Captured output bytes.
    /// - `usize` - Maximum retained byte length.
    /// - `bool` - Whether upstream capture already dropped bytes.
    ///
    /// # Returns
    ///
    /// - `(String, bool)` - Safely decoded string and truncation flag.
    #[must_use]
    pub fn truncate_utf8_bytes(
        bytes: &[u8],
        max_bytes: usize,
        upstream_truncated: bool,
    ) -> (String, bool) {
        truncate_utf8_safe(bytes, max_bytes, upstream_truncated)
    }

    /// Evaluates whether `raw` may be accessed under `access` and records the decision in the audit log.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Target path (relative to `workspace_root` or absolute).
    /// - `SandboxAccessKind` - Requested filesystem access mode.
    ///
    /// # Returns
    ///
    /// - `SandboxDecision` - Structured allow/deny decision.
    #[must_use]
    pub fn check_path(&self, raw: &Path, access: SandboxAccessKind) -> SandboxDecision {
        let Self { inner } = self;
        let mut guard: RwLockWriteGuard<'_, SandboxEngineState> = safe_rwlock_write(inner);
        let backend: SandboxBackend = guard.capabilities.get_backend();
        let decision: SandboxDecision = Self::eval_path(&guard.policy, backend, raw, access);
        let action: &'static str = match access {
            SandboxAccessKind::Read => SB_ACT_PATH_READ,
            SandboxAccessKind::Write => SB_ACT_PATH_WRITE,
            SandboxAccessKind::Execute => SB_ACT_PATH_EXEC,
        };
        let target: String = raw.to_string_lossy().into_owned();
        Self::record_audit_locked(&mut guard, action, &target, &decision, None, 0, false);
        decision
    }

    /// Evaluates a [`SandboxCommandRequest`] against the active policy and records an audit entry.
    ///
    /// # Arguments
    ///
    /// - `&SandboxCommandRequest` - Command request to validate.
    ///
    /// # Returns
    ///
    /// - `SandboxDecision` - Structured allow/deny decision.
    #[must_use]
    pub fn evaluate_command(&self, request: &SandboxCommandRequest) -> SandboxDecision {
        let Self { inner } = self;
        let mut guard: RwLockWriteGuard<'_, SandboxEngineState> = safe_rwlock_write(inner);
        let backend: SandboxBackend = guard.capabilities.get_backend();
        let decision: SandboxDecision = Self::eval_command(&guard.policy, backend, request);
        let target: String = request.audit_target();
        Self::record_audit_locked(
            &mut guard,
            SB_ACT_CMD_CHECK,
            &target,
            &decision,
            None,
            0,
            false,
        );
        decision
    }

    /// Sanitizes the current process environment merged with `policy.extra_env` and `request_overrides`.
    ///
    /// # Arguments
    ///
    /// - `&BTreeMap<String, String>` - Per-command environment overrides.
    ///
    /// # Returns
    ///
    /// - `(BTreeMap<String, String>, Vec<String>)` - Sanitized environment and sorted scrubbed key names.
    #[must_use]
    pub fn sanitize_env(
        &self,
        request_overrides: &BTreeMap<String, String>,
    ) -> (BTreeMap<String, String>, Vec<String>) {
        let policy: SandboxPolicy = self.policy();
        let host_env: BTreeMap<String, String> = env::vars().collect();
        Self::sanitize_env_from(&policy, &host_env, request_overrides)
    }

    /// Deterministically sanitizes an explicit `host_env` map without touching process-global environment variables.
    ///
    /// # Arguments
    ///
    /// - `&SandboxPolicy` - Policy supplying allowlist, secret suffixes, and extra env entries.
    /// - `&BTreeMap<String, String>` - Simulated host environment map.
    /// - `&BTreeMap<String, String>` - Per-command environment overrides.
    ///
    /// # Returns
    ///
    /// - `(BTreeMap<String, String>, Vec<String>)` - Sanitized environment and sorted scrubbed key names.
    #[must_use]
    pub fn sanitize_env_from(
        policy: &SandboxPolicy,
        host_env: &BTreeMap<String, String>,
        request_overrides: &BTreeMap<String, String>,
    ) -> (BTreeMap<String, String>, Vec<String>) {
        let unrestricted: bool = policy.is_unrestricted();
        let preserve_home: bool = policy.get_mode() == SandboxMode::WorkspaceWrite;
        let mut clean: BTreeMap<String, String> = BTreeMap::new();
        let mut scrubbed_set: HashSet<String> = HashSet::new();
        let allow_upper: HashSet<String> = policy
            .get_allowed_env_vars()
            .iter()
            .map(|k: &String| k.trim().to_ascii_uppercase())
            .collect();
        let suffixes: &[String] = policy.get_secret_env_suffixes();
        for (key, val) in host_env {
            if key.is_empty()
                || key.contains('=')
                || key.as_bytes().contains(&SB_NUL_BYTE)
                || val.as_bytes().contains(&SB_NUL_BYTE)
            {
                let _: bool = scrubbed_set.insert(key.clone());
                continue;
            }
            if !unrestricted && is_scrubbed_env_key(key, suffixes) {
                let _: bool = scrubbed_set.insert(key.clone());
                continue;
            }
            let key_upper: String = key.to_ascii_uppercase();
            let home_passthrough: bool =
                preserve_home && (key_upper == SB_ENV_HOME || key_upper == SB_ENV_USERPROFILE);
            let allow_direct: bool = unrestricted || home_passthrough;
            if allow_direct || allow_upper.contains(&key_upper) {
                let _: Option<String> = clean.insert(key.clone(), val.clone());
            }
        }
        for (key, val) in policy
            .get_extra_env()
            .iter()
            .chain(request_overrides.iter())
        {
            if key.is_empty()
                || key.contains('=')
                || key.as_bytes().contains(&SB_NUL_BYTE)
                || val.as_bytes().contains(&SB_NUL_BYTE)
            {
                let _: bool = scrubbed_set.insert(key.clone());
                continue;
            }
            if !unrestricted && is_scrubbed_env_key(key, suffixes) {
                let _: bool = scrubbed_set.insert(key.clone());
                let _: Option<String> = clean.remove(key);
                continue;
            }
            let _: Option<String> = clean.insert(key.clone(), val.clone());
        }
        let mut scrubbed: Vec<String> = scrubbed_set.into_iter().collect();
        scrubbed.sort();
        (clean, scrubbed)
    }

    /// Inserts every strict ancestor directory of `path` into `ancestors` for scoped `file-read-metadata` traversal.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Canonicalized path whose ancestors must be traversable.
    /// - `&mut BTreeSet<String>` - Deduplicated sorted set of ancestor literal paths.
    fn collect_ancestor_literals(path: &Path, ancestors: &mut BTreeSet<String>) {
        let mut cursor: Option<&Path> = path.parent();
        while let Some(parent) = cursor {
            let text: String = parent.to_string_lossy().into_owned();
            if !text.is_empty() {
                let _: bool = ancestors.insert(text);
            }
            cursor = parent.parent();
        }
    }

    /// Generates a strict default-deny macOS Seatbelt SBPL profile for `policy` and `canonical_workspace`.
    ///
    /// # Arguments
    ///
    /// - `&SandboxPolicy` - Active sandbox policy.
    /// - `&Path` - Canonicalized workspace root path.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - SBPL profile text or escaping error.
    pub fn generate_seatbelt_profile(
        policy: &SandboxPolicy,
        canonical_workspace: &Path,
    ) -> Result<String, String> {
        Self::generate_seatbelt_profile_with_temp(policy, canonical_workspace, None)
    }

    /// Generates a strict default-deny macOS Seatbelt SBPL profile with an optional private per-invocation temporary directory.
    ///
    /// # Arguments
    ///
    /// - `&SandboxPolicy` - Active sandbox policy.
    /// - `&Path` - Canonicalized workspace root path.
    /// - `Option<&Path>` - Optional canonicalized private temporary directory mounted read-write.
    ///
    /// # Returns
    ///
    /// - `Result<String, String>` - SBPL profile text or fail-closed error.
    pub(crate) fn generate_seatbelt_profile_with_temp(
        policy: &SandboxPolicy,
        canonical_workspace: &Path,
        private_temp: Option<&Path>,
    ) -> Result<String, String> {
        let mut profile: String = String::from(SB_SBPL_HEADER);
        let network_enabled: bool =
            !matches!(policy.effective_network(), SandboxNetworkPolicy::DenyAll);
        let is_workspace_write: bool = matches!(
            policy.get_mode(),
            SandboxMode::WorkspaceWrite | SandboxMode::FullAccess
        );
        profile.push_str(SB_SBPL_ALLOW_MACH_OPEN);
        for svc in SB_SBPL_MACH_SERVICES {
            let esc: String = escape_sbpl_literal(svc)?;
            profile.push_str(&format!("  (global-name \"{esc}\")\n"));
        }
        if network_enabled {
            for svc in SB_SBPL_NET_MACH_SERVICES {
                let esc: String = escape_sbpl_literal(svc)?;
                profile.push_str(&format!("  (global-name \"{esc}\")\n"));
            }
        }
        profile.push_str(")\n");
        if network_enabled {
            profile.push_str(SB_SBPL_ALLOW_IPC_POSIX_SHM);
        }
        let mut meta_ancestors: BTreeSet<String> = SB_SBPL_META_LITERALS
            .iter()
            .map(|lit: &&str| (*lit).to_string())
            .collect();
        let mut extra_reads: Vec<PathBuf> = Vec::new();
        for extra in policy.get_allowed_read_paths() {
            if let Ok(canon) = canonicalize_with_leaf(canonical_workspace, extra) {
                Self::collect_ancestor_literals(&canon, &mut meta_ancestors);
                extra_reads.push(canon);
            }
        }
        let mut toolchain_reads: Vec<PathBuf> = Vec::new();
        let mut toolchain_writes: Vec<PathBuf> = Vec::new();
        for env_key in [SB_ENV_RUSTUP_HOME, SB_ENV_CARGO_HOME] {
            if let Ok(raw_dir) = env::var(env_key) {
                let candidate: PathBuf = PathBuf::from(raw_dir.trim());
                if candidate.is_dir()
                    && let Ok(canon) = fs::canonicalize(&candidate)
                {
                    Self::collect_ancestor_literals(&canon, &mut meta_ancestors);
                    toolchain_reads.push(canon.clone());
                    if is_workspace_write {
                        toolchain_writes.push(canon);
                    }
                }
            }
        }
        if let Some(home_dir) = resolve_home_dir() {
            if is_workspace_write {
                let canon_home: PathBuf =
                    fs::canonicalize(&home_dir).unwrap_or_else(|_| home_dir.clone());
                let _: bool = meta_ancestors.insert(canon_home.to_string_lossy().into_owned());
                Self::collect_ancestor_literals(&canon_home, &mut meta_ancestors);
            }
            for rel_tc in SB_SBPL_READ_HOME_TOOLCHAIN_SUBPATHS {
                let candidate: PathBuf = home_dir.join(rel_tc);
                if candidate.exists()
                    && let Ok(canon) = fs::canonicalize(&candidate)
                {
                    Self::collect_ancestor_literals(&canon, &mut meta_ancestors);
                    toolchain_reads.push(canon);
                }
            }
            if is_workspace_write {
                for rel_cache in SB_SBPL_WRITE_HOME_TOOLCHAIN_CACHES {
                    let candidate: PathBuf = home_dir.join(rel_cache);
                    if candidate.exists()
                        && let Ok(canon) = fs::canonicalize(&candidate)
                    {
                        Self::collect_ancestor_literals(&canon, &mut meta_ancestors);
                        toolchain_writes.push(canon);
                    }
                }
            }
        }
        let enclosing_git_dirs: Vec<PathBuf> = resolve_enclosing_git_dirs(canonical_workspace);
        for git_dir in &enclosing_git_dirs {
            Self::collect_ancestor_literals(git_dir, &mut meta_ancestors);
        }
        let mut extra_writes: Vec<PathBuf> = Vec::new();
        for extra in policy.get_allowed_write_paths() {
            if let Ok(canon) = canonicalize_with_leaf(canonical_workspace, extra) {
                Self::collect_ancestor_literals(&canon, &mut meta_ancestors);
                extra_writes.push(canon);
            }
        }
        Self::collect_ancestor_literals(canonical_workspace, &mut meta_ancestors);
        if let Some(tmp_dir) = private_temp {
            Self::collect_ancestor_literals(tmp_dir, &mut meta_ancestors);
        }
        profile.push_str(SB_SBPL_ALLOW_META_OPEN);
        for anc in &meta_ancestors {
            let esc: String = escape_sbpl_literal(anc)?;
            profile.push_str(&format!("  (literal \"{esc}\")\n"));
        }
        profile.push_str(")\n");
        profile.push_str(SB_SBPL_ALLOW_READ_OPEN);
        for lit in SB_SBPL_READ_LITERALS {
            let esc: String = escape_sbpl_literal(lit)?;
            profile.push_str(&format!("  (literal \"{esc}\")\n"));
        }
        for sub in SB_SBPL_READ_SUBPATHS {
            let esc: String = escape_sbpl_literal(sub)?;
            profile.push_str(&format!("  (subpath \"{esc}\")\n"));
        }
        let dev_fd_esc: String = escape_sbpl_literal(SB_PATH_DEV_FD)?;
        profile.push_str(&format!("  (subpath \"{dev_fd_esc}\")\n"));
        let ws_str: String = canonical_workspace.to_string_lossy().into_owned();
        let ws_esc: String = escape_sbpl_literal(&ws_str)?;
        profile.push_str(&format!("  (subpath \"{ws_esc}\")\n"));
        if let Some(tmp_dir) = private_temp {
            let esc: String = escape_sbpl_literal(&tmp_dir.to_string_lossy())?;
            profile.push_str(&format!("  (subpath \"{esc}\")\n"));
        }
        if is_workspace_write {
            let tmp_esc: String = escape_sbpl_literal(SB_PATH_TMP)?;
            let priv_tmp_esc: String = escape_sbpl_literal(SB_PATH_PRIVATE_TMP)?;
            profile.push_str(&format!("  (subpath \"{tmp_esc}\")\n"));
            profile.push_str(&format!("  (subpath \"{priv_tmp_esc}\")\n"));
        }
        for canon in extra_reads
            .iter()
            .chain(extra_writes.iter())
            .chain(toolchain_reads.iter())
            .chain(toolchain_writes.iter())
            .chain(enclosing_git_dirs.iter())
        {
            let esc: String = escape_sbpl_literal(&canon.to_string_lossy())?;
            profile.push_str(&format!("  (subpath \"{esc}\")\n"));
        }
        profile.push_str(")\n");
        profile.push_str(SB_SBPL_ALLOW_WRITE_OPEN);
        for lit in SB_SBPL_WRITE_LITERALS {
            let esc: String = escape_sbpl_literal(lit)?;
            profile.push_str(&format!("  (literal \"{esc}\")\n"));
        }
        profile.push_str(&format!("  (subpath \"{dev_fd_esc}\")\n"));
        if let Some(tmp_dir) = private_temp {
            let esc: String = escape_sbpl_literal(&tmp_dir.to_string_lossy())?;
            profile.push_str(&format!("  (subpath \"{esc}\")\n"));
        }
        if is_workspace_write {
            let tmp_esc: String = escape_sbpl_literal(SB_PATH_TMP)?;
            let priv_tmp_esc: String = escape_sbpl_literal(SB_PATH_PRIVATE_TMP)?;
            profile.push_str(&format!("  (subpath \"{tmp_esc}\")\n"));
            profile.push_str(&format!("  (subpath \"{priv_tmp_esc}\")\n"));
            profile.push_str(&format!("  (subpath \"{ws_esc}\")\n"));
            for canon in extra_writes
                .iter()
                .chain(toolchain_writes.iter())
                .chain(enclosing_git_dirs.iter())
            {
                let esc: String = escape_sbpl_literal(&canon.to_string_lossy())?;
                profile.push_str(&format!("  (subpath \"{esc}\")\n"));
            }
        }
        profile.push_str(")\n");
        profile.push_str(SB_SBPL_ALLOW_IOCTL);
        let denied_list: Vec<PathBuf> = Self::collect_denied_paths(policy, canonical_workspace);
        if !denied_list.is_empty() || policy.get_enforce_sensitive_defaults() {
            profile.push_str(SB_SBPL_DENY_RW_OPEN);
            for denied in denied_list {
                let esc: String = escape_sbpl_literal(&denied.to_string_lossy())?;
                profile.push_str(&format!("  (subpath \"{esc}\")\n"));
            }
            if policy.get_enforce_sensitive_defaults() {
                for git_dir in &enclosing_git_dirs {
                    let hooks_esc: String =
                        escape_sbpl_literal(&git_dir.join(SB_GIT_HOOKS_SEG).to_string_lossy())?;
                    profile.push_str(&format!("  (subpath \"{hooks_esc}\")\n"));
                }
                profile.push_str(&format!("  (regex #\"{SB_SBPL_DENY_DOTENV_REGEX}\")\n"));
            }
            profile.push_str(")\n");
        }
        if policy.get_enforce_sensitive_defaults() {
            profile.push_str(SB_SBPL_ALLOW_READ_OPEN);
            profile.push_str(&format!(
                "  (require-all (subpath \"{ws_esc}\") (regex #\"{SB_SBPL_ALLOW_DOTENV_EXAMPLES_REGEX}\"))\n"
            ));
            for canon in extra_reads.iter().chain(extra_writes.iter()) {
                let esc: String = escape_sbpl_literal(&canon.to_string_lossy())?;
                profile.push_str(&format!(
                    "  (require-all (subpath \"{esc}\") (regex #\"{SB_SBPL_ALLOW_DOTENV_EXAMPLES_REGEX}\"))\n"
                ));
            }
            profile.push_str(")\n");
            if is_workspace_write {
                profile.push_str(SB_SBPL_ALLOW_WRITE_OPEN);
                profile.push_str(&format!(
                    "  (require-all (subpath \"{ws_esc}\") (regex #\"{SB_SBPL_ALLOW_DOTENV_EXAMPLES_REGEX}\"))\n"
                ));
                for canon in &extra_writes {
                    let esc: String = escape_sbpl_literal(&canon.to_string_lossy())?;
                    profile.push_str(&format!(
                        "  (require-all (subpath \"{esc}\") (regex #\"{SB_SBPL_ALLOW_DOTENV_EXAMPLES_REGEX}\"))\n"
                    ));
                }
                profile.push_str(")\n");
            }
            profile.push_str(SB_SBPL_DENY_WRITE_OPEN);
            let mut git_cfgs: BTreeSet<String> = BTreeSet::new();
            let _: bool = git_cfgs.insert(
                canonical_workspace
                    .join(SB_GIT_CONFIG_REL)
                    .to_string_lossy()
                    .into_owned(),
            );
            for canon in extra_reads.iter().chain(extra_writes.iter()) {
                let _: bool =
                    git_cfgs.insert(canon.join(SB_GIT_CONFIG_REL).to_string_lossy().into_owned());
            }
            for git_dir in &enclosing_git_dirs {
                let _: bool = git_cfgs.insert(
                    git_dir
                        .join(SB_GIT_CONFIG_SEG)
                        .to_string_lossy()
                        .into_owned(),
                );
            }
            for cfg_path in git_cfgs {
                let esc: String = escape_sbpl_literal(&cfg_path)?;
                profile.push_str(&format!("  (literal \"{esc}\")\n"));
            }
            profile.push_str(")\n");
        }
        match policy.effective_network() {
            SandboxNetworkPolicy::DenyAll => profile.push_str(SB_SBPL_NET_DENY),
            SandboxNetworkPolicy::LoopbackOnly => profile.push_str(SB_SBPL_NET_LOOPBACK),
            SandboxNetworkPolicy::AllowHosts(_) => {
                return Err(SB_ERR_ALLOW_HOSTS_UNSUPPORTED.to_string());
            }
            SandboxNetworkPolicy::AllowAll => profile.push_str(SB_SBPL_NET_ALLOW),
        }
        Ok(profile)
    }

    /// Builds a validated [`SandboxCommandPlan`] targeting this engine's probed backend.
    ///
    /// # Arguments
    ///
    /// - `&SandboxCommandRequest` - Command request to validate and plan.
    ///
    /// # Returns
    ///
    /// - `Result<SandboxCommandPlan, SandboxDecision>` - Concrete launch plan or deny decision.
    pub fn plan_command(
        &self,
        request: &SandboxCommandRequest,
    ) -> Result<SandboxCommandPlan, SandboxDecision> {
        let policy: SandboxPolicy = self.policy();
        let caps: SandboxCapabilities = self.capabilities();
        let backend: SandboxBackend = caps.get_backend();
        Self::plan_command_for_backend(&policy, &caps, backend, request)
    }

    /// Deterministically validates `request` and builds a [`SandboxCommandPlan`] for an explicit `backend`.
    ///
    /// # Arguments
    ///
    /// - `&SandboxPolicy` - Active policy.
    /// - `&SandboxCapabilities` - Probed capability metadata providing wrapper binary paths.
    /// - `SandboxBackend` - Target backend for wrapper generation.
    /// - `&SandboxCommandRequest` - Command request to plan.
    ///
    /// # Returns
    ///
    /// - `Result<SandboxCommandPlan, SandboxDecision>` - Launch plan or fail-closed deny decision.
    pub fn plan_command_for_backend(
        policy: &SandboxPolicy,
        capabilities: &SandboxCapabilities,
        backend: SandboxBackend,
        request: &SandboxCommandRequest,
    ) -> Result<SandboxCommandPlan, SandboxDecision> {
        Self::plan_command_for_backend_with_temp(policy, capabilities, backend, request, None)
    }

    /// Deterministically validates `request` and builds a [`SandboxCommandPlan`] with an optional private per-invocation temporary directory.
    ///
    /// # Arguments
    ///
    /// - `&SandboxPolicy` - Active policy.
    /// - `&SandboxCapabilities` - Probed capability metadata providing wrapper binary paths.
    /// - `SandboxBackend` - Target backend for wrapper generation.
    /// - `&SandboxCommandRequest` - Command request to plan.
    /// - `Option<&Path>` - Optional private temporary directory mounted read-write on macOS Seatbelt.
    ///
    /// # Returns
    ///
    /// - `Result<SandboxCommandPlan, SandboxDecision>` - Launch plan or fail-closed deny decision.
    pub(crate) fn plan_command_for_backend_with_temp(
        policy: &SandboxPolicy,
        capabilities: &SandboxCapabilities,
        backend: SandboxBackend,
        request: &SandboxCommandRequest,
        private_temp: Option<&Path>,
    ) -> Result<SandboxCommandPlan, SandboxDecision> {
        let decision: SandboxDecision = Self::eval_command(policy, backend, request);
        if !decision.is_allowed() {
            return Err(decision);
        }
        if !backend.supports_local_exec() {
            return Err(SandboxDecision::deny(
                backend,
                SB_RULE_EXEC_UNSUPPORTED,
                SB_ERR_EXEC_UNSUPPORTED.to_string(),
            ));
        }
        let bypass_wrapper: bool = (policy.get_mode() == SandboxMode::Disabled
            && policy.get_disabled_override())
            || (policy.get_mode() == SandboxMode::FullAccess && policy.get_full_access_confirmed());
        let iso: SandboxIsolationLevel = if bypass_wrapper {
            SandboxIsolationLevel::None
        } else {
            backend.isolation_level()
        };
        if !bypass_wrapper && policy.get_require_os_isolation() && !iso.is_os_enforced() {
            return Err(SandboxDecision::deny(
                backend,
                SB_RULE_OS_ISO_REQUIRED,
                SB_ERR_OS_ISO_REQUIRED.to_string(),
            ));
        }
        let canon_ws: PathBuf = canonicalize_with_leaf(policy.get_workspace_root(), Path::new(""))
            .map_err(|err: String| SandboxDecision::deny(backend, SB_RULE_INVALID_PATH, err))?;
        let working_dir: PathBuf = match request.try_get_cwd() {
            Some(cwd) => canonicalize_with_leaf(&canon_ws, cwd)
                .map_err(|err: String| SandboxDecision::deny(backend, SB_RULE_INVALID_PATH, err))?,
            None => canon_ws.clone(),
        };
        let (inner_program, inner_args): (String, Vec<String>) = if request.get_use_shell() {
            if matches!(backend, SandboxBackend::WindowsRestricted) {
                (
                    WINDOWS_SHELL_BIN.to_string(),
                    vec![
                        WINDOWS_SHELL_FLAG.to_string(),
                        request.get_program().clone(),
                    ],
                )
            } else {
                (
                    POSIX_SHELL_BIN.to_string(),
                    vec![POSIX_SHELL_FLAG.to_string(), request.get_program().clone()],
                )
            }
        } else {
            (request.get_program().clone(), request.get_args().clone())
        };
        let host_env: BTreeMap<String, String> = env::vars().collect();
        let (clean_env, scrubbed_env_keys): (BTreeMap<String, String>, Vec<String>) =
            Self::sanitize_env_from(policy, &host_env, request.get_env_overrides());
        let mut warnings: Vec<String> = decision.get_warnings().clone();
        if bypass_wrapper {
            return Ok(SandboxCommandPlan {
                backend,
                isolation_level: iso,
                launch_program: inner_program,
                launch_args: inner_args,
                working_dir,
                env: clean_env,
                scrubbed_env_keys,
                seatbelt_profile: None,
                warnings,
            });
        }
        let (launch_program, launch_args, seatbelt_profile): (String, Vec<String>, Option<String>) =
            match backend {
                SandboxBackend::MacosSeatbelt => {
                    let profile: String =
                        Self::generate_seatbelt_profile_with_temp(policy, &canon_ws, private_temp)
                            .map_err(|err: String| {
                                SandboxDecision::deny(backend, SB_RULE_PLAN_FAILED, err)
                            })?;
                    let mut args: Vec<String> = vec![
                        "-p".to_string(),
                        profile.clone(),
                        "--".to_string(),
                        inner_program,
                    ];
                    args.extend(inner_args);
                    (SB_BIN_SEATBELT.to_string(), args, Some(profile))
                }
                SandboxBackend::LinuxBubblewrap => {
                    let args: Vec<String> = Self::build_bwrap_args(
                        policy,
                        capabilities,
                        backend,
                        &canon_ws,
                        &working_dir,
                        &inner_program,
                        &inner_args,
                    )?;
                    (capabilities.bwrap_program(), args, None)
                }
                SandboxBackend::LinuxUnsharePrlimit => {
                    let mut args: Vec<String> = vec!["-Ur".to_string()];
                    match policy.effective_network() {
                        SandboxNetworkPolicy::DenyAll => args.push("-n".to_string()),
                        SandboxNetworkPolicy::LoopbackOnly => {
                            return Err(SandboxDecision::deny(
                                backend,
                                SB_RULE_NETWORK_DENIED,
                                SB_ERR_BWRAP_LOOPBACK_UNSUPPORTED.to_string(),
                            ));
                        }
                        SandboxNetworkPolicy::AllowHosts(_) => {
                            return Err(SandboxDecision::deny(
                                backend,
                                SB_RULE_NETWORK_DENIED,
                                SB_ERR_ALLOW_HOSTS_UNSUPPORTED.to_string(),
                            ));
                        }
                        SandboxNetworkPolicy::AllowAll => {}
                    }
                    args.push("--".to_string());
                    Self::append_prlimit_command(
                        policy.get_limits(),
                        &capabilities.prlimit_program(),
                        &inner_program,
                        &inner_args,
                        &mut args,
                    );
                    (capabilities.unshare_program(), args, None)
                }
                SandboxBackend::LinuxPrlimit => {
                    let mut args: Vec<String> = Vec::new();
                    Self::append_prlimit_flags(policy.get_limits(), &mut args);
                    args.push("--".to_string());
                    args.push(inner_program);
                    args.extend(inner_args);
                    (capabilities.prlimit_program(), args, None)
                }
                SandboxBackend::WindowsRestricted | SandboxBackend::PolicyOnly => {
                    warnings.push(SB_WARN_POLICY_ONLY.to_string());
                    (inner_program, inner_args, None)
                }
                SandboxBackend::AppContainer
                | SandboxBackend::WasmPolicyOnly
                | SandboxBackend::Unsupported => {
                    return Err(SandboxDecision::deny(
                        backend,
                        SB_RULE_EXEC_UNSUPPORTED,
                        SB_ERR_EXEC_UNSUPPORTED.to_string(),
                    ));
                }
            };
        Ok(SandboxCommandPlan {
            backend,
            isolation_level: iso,
            launch_program,
            launch_args,
            working_dir,
            env: clean_env,
            scrubbed_env_keys,
            seatbelt_profile,
            warnings,
        })
    }

    /// Executes `request` synchronously under the active sandbox backend without external cancellation.
    ///
    /// # Arguments
    ///
    /// - `&SandboxCommandRequest` - Command request to run.
    ///
    /// # Returns
    ///
    /// - `Result<SandboxCommandOutput, SandboxDecision>` - Captured output or fail-closed denial.
    pub fn execute_blocking(
        &self,
        request: &SandboxCommandRequest,
    ) -> Result<SandboxCommandOutput, SandboxDecision> {
        let never_cancel: AtomicBool = AtomicBool::new(false);
        self.execute_blocking_cancellable(request, &never_cancel)
    }

    /// Executes `request` synchronously with cooperative cancellation, timeout kill, bounded UTF-8 capture, and auditing.
    ///
    /// # Arguments
    ///
    /// - `&SandboxCommandRequest` - Command request to run.
    /// - `&AtomicBool` - Cooperative cancellation flag polled during execution.
    ///
    /// # Returns
    ///
    /// - `Result<SandboxCommandOutput, SandboxDecision>` - Captured output or fail-closed denial/spawn error.
    pub fn execute_blocking_cancellable(
        &self,
        request: &SandboxCommandRequest,
        cancel_flag: &AtomicBool,
    ) -> Result<SandboxCommandOutput, SandboxDecision> {
        let target: String = request.audit_target();
        #[cfg(target_arch = "wasm32")]
        {
            let _: &AtomicBool = cancel_flag;
            let plan: SandboxCommandPlan = match self.plan_command(request) {
                Ok(plan) => plan,
                Err(deny) => {
                    self.record_audit(SB_ACT_CMD_EXEC, &target, &deny, None, 0, false);
                    return Err(deny);
                }
            };
            let deny: SandboxDecision = SandboxDecision::deny(
                plan.get_backend(),
                SB_RULE_EXEC_UNSUPPORTED,
                SB_ERR_EXEC_UNSUPPORTED.to_string(),
            );
            self.record_audit(SB_ACT_CMD_EXEC, &target, &deny, None, 0, false);
            Err(deny)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let policy: SandboxPolicy = self.policy();
            let caps: SandboxCapabilities = self.capabilities();
            let backend: SandboxBackend = caps.get_backend();
            let bypass_wrapper: bool = (policy.get_mode() == SandboxMode::Disabled
                && policy.get_disabled_override())
                || (policy.get_mode() == SandboxMode::FullAccess
                    && policy.get_full_access_confirmed());
            let private_tmp: Option<PathBuf> = {
                #[cfg(target_os = "macos")]
                {
                    if backend == SandboxBackend::MacosSeatbelt && !bypass_wrapper {
                        match create_private_sandbox_temp_dir() {
                            Ok(dir) => Some(dir),
                            Err(err) => {
                                let deny: SandboxDecision =
                                    SandboxDecision::deny(backend, SB_RULE_PLAN_FAILED, err);
                                self.record_audit(SB_ACT_CMD_EXEC, &target, &deny, None, 0, false);
                                return Err(deny);
                            }
                        }
                    } else {
                        None
                    }
                }
                #[cfg(not(target_os = "macos"))]
                {
                    None
                }
            };
            let plan: SandboxCommandPlan = match Self::plan_command_for_backend_with_temp(
                &policy,
                &caps,
                backend,
                request,
                private_tmp.as_deref(),
            ) {
                Ok(plan) => plan,
                Err(deny) => {
                    if let Some(ref tmp_dir) = private_tmp {
                        let _: Result<(), io::Error> = fs::remove_dir_all(tmp_dir);
                    }
                    self.record_audit(SB_ACT_CMD_EXEC, &target, &deny, None, 0, false);
                    return Err(deny);
                }
            };
            let limits: SandboxResourceLimits = *policy.get_limits();
            let default_timeout: u64 = limits.get_timeout_ms().max(1);
            let max_override_timeout: u64 = default_timeout.max(SANDBOX_MAX_TIMEOUT_OVERRIDE_MS);
            let effective_timeout_ms: u64 = match request.try_get_timeout_override_ms() {
                Some(override_ms) => override_ms.clamp(1, max_override_timeout),
                None => default_timeout,
            };
            let started: Instant = Instant::now();
            let mut cmd: Command = Command::new(plan.get_launch_program());
            let _: &mut Command = cmd
                .args(plan.get_launch_args())
                .current_dir(plan.get_working_dir())
                .env_clear()
                .envs(plan.get_env())
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            if let Some(ref tmp_dir) = private_tmp {
                let _: &mut Command = cmd
                    .env(SB_ENV_TMPDIR, tmp_dir)
                    .env(SB_ENV_TEMP, tmp_dir)
                    .env("TMP", tmp_dir);
                #[cfg(target_os = "macos")]
                {
                    let _: &mut Command = cmd
                        .env(SB_ENV_XCRUN_CACHE_PATH, tmp_dir.join(SB_XCRUN_CACHE_FILE))
                        .env(SB_ENV_DARWIN_USER_TEMP_DIR, tmp_dir);
                }
                if !plan.get_env().contains_key(SB_ENV_HOME) {
                    if policy.get_mode() == SandboxMode::Restricted {
                        let _: &mut Command = cmd.env(SB_ENV_HOME, tmp_dir);
                    } else if let Some(real_home) = resolve_home_dir() {
                        let _: &mut Command = cmd.env(SB_ENV_HOME, real_home);
                    } else {
                        let _: &mut Command = cmd.env(SB_ENV_HOME, tmp_dir);
                    }
                }
            }
            #[cfg(target_os = "macos")]
            {
                let host_home: Option<PathBuf> = resolve_home_dir();
                let resolved_rustup: Option<PathBuf> = env::var(SB_ENV_RUSTUP_HOME)
                    .ok()
                    .map(|v: String| PathBuf::from(v.trim()))
                    .filter(|p: &PathBuf| p.is_dir())
                    .or_else(|| {
                        host_home
                            .as_ref()
                            .map(|h: &PathBuf| h.join(".rustup"))
                            .filter(|p: &PathBuf| p.is_dir())
                    });
                let resolved_cargo: Option<PathBuf> = env::var(SB_ENV_CARGO_HOME)
                    .ok()
                    .map(|v: String| PathBuf::from(v.trim()))
                    .filter(|p: &PathBuf| p.is_dir())
                    .or_else(|| {
                        host_home
                            .as_ref()
                            .map(|h: &PathBuf| h.join(".cargo"))
                            .filter(|p: &PathBuf| p.is_dir())
                    });
                if !plan.get_env().contains_key(SB_ENV_RUSTUP_HOME)
                    && let Some(ref rustup_dir) = resolved_rustup
                {
                    let _: &mut Command = cmd.env(SB_ENV_RUSTUP_HOME, rustup_dir);
                }
                if !plan.get_env().contains_key(SB_ENV_CARGO_HOME)
                    && let Some(ref cargo_dir) = resolved_cargo
                {
                    let _: &mut Command = cmd.env(SB_ENV_CARGO_HOME, cargo_dir);
                }
                let base_path: String =
                    plan.get_env().get(SB_ENV_PATH).cloned().unwrap_or_default();
                let mut path_parts: Vec<String> = base_path
                    .split(':')
                    .filter(|seg: &&str| !seg.trim().is_empty())
                    .map(ToString::to_string)
                    .collect();
                let mut extra_bins: Vec<PathBuf> =
                    SB_MACOS_EXTRA_PATH_DIRS.iter().map(PathBuf::from).collect();
                if let Some(ref cargo_dir) = resolved_cargo {
                    extra_bins.push(cargo_dir.join("bin"));
                }
                if let Some(ref home_dir) = host_home {
                    extra_bins.push(home_dir.join(".local/bin"));
                }
                for bin_dir in extra_bins {
                    if bin_dir.is_dir() {
                        let text: String = bin_dir.to_string_lossy().into_owned();
                        if !path_parts.iter().any(|p: &String| p == &text) {
                            path_parts.push(text);
                        }
                    }
                }
                if !path_parts.is_empty() {
                    let _: &mut Command = cmd.env(SB_ENV_PATH, path_parts.join(":"));
                }
            }
            #[cfg(unix)]
            {
                if !bypass_wrapper && policy.get_mode() == SandboxMode::Restricted {
                    if !request
                        .get_env_overrides()
                        .contains_key(SB_ENV_GIT_CONFIG_GLOBAL)
                    {
                        let _: &mut Command = cmd.env(SB_ENV_GIT_CONFIG_GLOBAL, SB_PATH_DEV_NULL);
                    }
                    if !request
                        .get_env_overrides()
                        .contains_key(SB_ENV_GIT_CONFIG_NOSYSTEM)
                    {
                        let _: &mut Command = cmd.env(SB_ENV_GIT_CONFIG_NOSYSTEM, "1");
                    }
                }
                let _: &mut Command = CommandExt::process_group(&mut cmd, 0);
            }
            #[cfg(target_os = "windows")]
            {
                let _: bool = bypass_wrapper;
                let _: &mut Command =
                    cmd.creation_flags(SB_WIN_CREATE_NO_WINDOW | SB_WIN_CREATE_NEW_PROCESS_GROUP);
            }
            #[cfg(not(any(unix, target_os = "windows")))]
            let _: bool = bypass_wrapper;
            let mut child: Child = match cmd.spawn() {
                Ok(child) => child,
                Err(err) => {
                    if let Some(ref tmp_dir) = private_tmp {
                        let _: Result<(), io::Error> = fs::remove_dir_all(tmp_dir);
                    }
                    let deny: SandboxDecision = SandboxDecision::deny(
                        plan.get_backend(),
                        SB_RULE_SPAWN_FAILED,
                        format!("failed to spawn `{}`: {err}", plan.get_launch_program()),
                    );
                    self.record_audit(SB_ACT_CMD_EXEC, &target, &deny, None, 0, false);
                    return Err(deny);
                }
            };
            let max_out: usize = limits.get_max_stdout_bytes();
            let max_err: usize = limits.get_max_stderr_bytes();
            let stdout_handle: Option<JoinHandle<(Vec<u8>, bool)>> = child
                .stdout
                .take()
                .map(|pipe: ChildStdout| spawn(move || drain_bounded_pipe(pipe, max_out)));
            let stderr_handle: Option<JoinHandle<(Vec<u8>, bool)>> = child
                .stderr
                .take()
                .map(|pipe: ChildStderr| spawn(move || drain_bounded_pipe(pipe, max_err)));
            let budget: Duration = Duration::from_millis(effective_timeout_ms);
            let mut timed_out: bool = false;
            let mut cancelled: bool = false;
            let mut status: Option<ExitStatus> = None;
            loop {
                if cancel_flag.load(Ordering::SeqCst) {
                    cancelled = true;
                    kill_sandbox_child_tree(&mut child);
                    break;
                }
                match child.try_wait() {
                    Ok(Some(exit)) => {
                        status = Some(exit);
                        break;
                    }
                    Ok(None) => {
                        if started.elapsed() >= budget {
                            timed_out = true;
                            kill_sandbox_child_tree(&mut child);
                            break;
                        }
                        sleep(Duration::from_millis(SB_POLL_INTERVAL_MS));
                    }
                    Err(_) => {
                        kill_sandbox_child_tree(&mut child);
                        break;
                    }
                }
            }
            let (raw_out, out_drop): (Vec<u8>, bool) = stdout_handle
                .and_then(|h: JoinHandle<(Vec<u8>, bool)>| h.join().ok())
                .unwrap_or_else(|| (Vec::new(), false));
            let (raw_err, err_drop): (Vec<u8>, bool) = stderr_handle
                .and_then(|h: JoinHandle<(Vec<u8>, bool)>| h.join().ok())
                .unwrap_or_else(|| (Vec::new(), false));
            let (stdout, stdout_truncated): (String, bool) =
                truncate_utf8_safe(&raw_out, max_out, out_drop);
            let (stderr, stderr_truncated): (String, bool) =
                truncate_utf8_safe(&raw_err, max_err, err_drop);
            let elapsed_ms: u64 = started.elapsed().as_millis() as u64;
            let exit_code: i32 = if timed_out {
                SHELL_COMMAND_TIMEOUT_EXIT_CODE
            } else if cancelled {
                SB_CANCELLED_EXIT_CODE
            } else {
                status.and_then(|s: ExitStatus| s.code()).unwrap_or(-1)
            };
            let decision: SandboxDecision = SandboxDecision::allow(
                plan.get_backend(),
                Some(plan.get_working_dir().clone()),
                plan.get_warnings().clone(),
            );
            if let Some(ref tmp_dir) = private_tmp {
                let _: Result<(), io::Error> = fs::remove_dir_all(tmp_dir);
            }
            self.record_audit(
                SB_ACT_CMD_EXEC,
                &target,
                &decision,
                Some(exit_code),
                elapsed_ms,
                timed_out,
            );
            Ok(SandboxCommandOutput {
                decision,
                exit_code,
                stdout,
                stderr,
                stdout_truncated,
                stderr_truncated,
                timed_out,
                cancelled,
                elapsed_ms,
                backend: plan.get_backend(),
                isolation_level: plan.get_isolation_level(),
                scrubbed_env_keys: plan.get_scrubbed_env_keys().clone(),
            })
        }
    }

    /// Executes `request` asynchronously, offloading blocking subprocess management onto Tokio's blocking pool on native targets.
    ///
    /// # Arguments
    ///
    /// - `SandboxCommandRequest` - Owned command request to run.
    /// - `Option<Arc<AtomicBool>>` - Optional cooperative cancellation flag.
    ///
    /// # Returns
    ///
    /// - `Result<SandboxCommandOutput, SandboxDecision>` - Captured output or fail-closed denial.
    pub async fn execute_async(
        &self,
        request: SandboxCommandRequest,
        cancel_flag: Option<Arc<AtomicBool>>,
    ) -> Result<SandboxCommandOutput, SandboxDecision> {
        let flag: Arc<AtomicBool> = cancel_flag.unwrap_or_else(|| Arc::new(AtomicBool::new(false)));
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Ok(handle) = Handle::try_current() {
                let engine: Self = self.clone();
                let flag_bg: Arc<AtomicBool> = Arc::clone(&flag);
                return match handle
                    .spawn_blocking(move || engine.execute_blocking_cancellable(&request, &flag_bg))
                    .await
                {
                    Ok(res) => res,
                    Err(err) => Err(SandboxDecision::deny(
                        self.capabilities().get_backend(),
                        SB_RULE_SPAWN_FAILED,
                        format!("sandbox worker join error: {err}"),
                    )),
                };
            }
        }
        self.execute_blocking_cancellable(&request, &flag)
    }

    /// Evaluates a path against `policy` without mutating the audit log.
    ///
    /// # Arguments
    ///
    /// - `&SandboxPolicy` - Policy to enforce.
    /// - `SandboxBackend` - Active backend for tagging the verdict.
    /// - `&Path` - Candidate path.
    /// - `SandboxAccessKind` - Requested access category.
    ///
    /// # Returns
    ///
    /// - `SandboxDecision` - Structured decision.
    #[must_use]
    fn eval_path(
        policy: &SandboxPolicy,
        backend: SandboxBackend,
        raw: &Path,
        access: SandboxAccessKind,
    ) -> SandboxDecision {
        if path_has_nul(raw) || path_has_nul(policy.get_workspace_root()) {
            return SandboxDecision::deny(backend, SB_RULE_NULL_BYTE, SB_ERR_NUL_BYTE.to_string());
        }
        if let Some(msg) = policy.missing_override_reason() {
            return SandboxDecision::deny(backend, SB_RULE_OVERRIDE_REQUIRED, msg.to_string());
        }
        let canon_ws: PathBuf =
            match canonicalize_with_leaf(policy.get_workspace_root(), Path::new("")) {
                Ok(p) => p,
                Err(err) => return SandboxDecision::deny(backend, SB_RULE_INVALID_PATH, err),
            };
        let canon_target: PathBuf = match canonicalize_with_leaf(&canon_ws, raw) {
            Ok(p) => p,
            Err(err) => return SandboxDecision::deny(backend, SB_RULE_INVALID_PATH, err),
        };
        if policy.get_mode() == SandboxMode::Disabled {
            return SandboxDecision::allow(backend, Some(canon_target), Vec::new());
        }
        if is_safe_device_path(&raw.to_string_lossy())
            && (policy.get_mode() != SandboxMode::Restricted)
            && !(access == SandboxAccessKind::Write && policy.get_mode() == SandboxMode::ReadOnly)
        {
            return SandboxDecision::allow(backend, Some(canon_target), Vec::new());
        }
        for denied in policy.get_denied_paths() {
            if let Ok(canon_denied) = canonicalize_with_leaf(&canon_ws, denied)
                && path_starts_with_normalized(&canon_target, &canon_denied)
            {
                return SandboxDecision::deny(
                    backend,
                    SB_RULE_DENIED_PATH,
                    SB_ERR_DENIED_PATH.to_string(),
                );
            }
        }
        if policy.is_unrestricted() {
            return SandboxDecision::allow(backend, Some(canon_target), Vec::new());
        }
        if policy.get_enforce_sensitive_defaults()
            && (is_default_sensitive_path(&canon_target)
                || (access == SandboxAccessKind::Write && is_git_config_path(&canon_target)))
        {
            return SandboxDecision::deny(
                backend,
                SB_RULE_SENSITIVE_PATH,
                SB_ERR_SENSITIVE_PATH.to_string(),
            );
        }
        if access == SandboxAccessKind::Write
            && matches!(
                policy.get_mode(),
                SandboxMode::ReadOnly | SandboxMode::Restricted
            )
        {
            return SandboxDecision::deny(
                backend,
                SB_RULE_READ_ONLY,
                SB_ERR_READ_ONLY_WRITE.to_string(),
            );
        }
        if path_starts_with_normalized(&canon_target, &canon_ws) {
            return SandboxDecision::allow(backend, Some(canon_target), Vec::new());
        }
        let extra_roots: &[PathBuf] = match access {
            SandboxAccessKind::Write => policy.get_allowed_write_paths(),
            SandboxAccessKind::Read | SandboxAccessKind::Execute => policy.get_allowed_read_paths(),
        };
        for root in extra_roots {
            if let Ok(canon_root) = canonicalize_with_leaf(&canon_ws, root)
                && path_starts_with_normalized(&canon_target, &canon_root)
            {
                return SandboxDecision::allow(backend, Some(canon_target), Vec::new());
            }
        }
        if access != SandboxAccessKind::Write {
            for root in policy.get_allowed_write_paths() {
                if let Ok(canon_root) = canonicalize_with_leaf(&canon_ws, root)
                    && path_starts_with_normalized(&canon_target, &canon_root)
                {
                    return SandboxDecision::allow(backend, Some(canon_target), Vec::new());
                }
            }
        }
        SandboxDecision::deny(backend, SB_RULE_OUTSIDE_WS, SB_ERR_OUTSIDE_WS.to_string())
    }

    /// Evaluates a command request against `policy` without mutating the audit log.
    ///
    /// # Arguments
    ///
    /// - `&SandboxPolicy` - Policy to enforce.
    /// - `SandboxBackend` - Active backend for tagging the verdict.
    /// - `&SandboxCommandRequest` - Request to validate.
    ///
    /// # Returns
    ///
    /// - `SandboxDecision` - Structured decision.
    #[must_use]
    fn eval_command(
        policy: &SandboxPolicy,
        backend: SandboxBackend,
        request: &SandboxCommandRequest,
    ) -> SandboxDecision {
        let program_trimmed: &str = request.get_program().trim();
        if program_trimmed.is_empty() {
            return SandboxDecision::deny(backend, SB_RULE_EMPTY_CMD, SB_ERR_EMPTY_CMD.to_string());
        }
        if request.get_program().as_bytes().contains(&SB_NUL_BYTE)
            || request
                .get_args()
                .iter()
                .any(|a: &String| a.as_bytes().contains(&SB_NUL_BYTE))
        {
            return SandboxDecision::deny(backend, SB_RULE_NULL_BYTE, SB_ERR_NUL_BYTE.to_string());
        }
        if let Some(msg) = policy.missing_override_reason() {
            return SandboxDecision::deny(backend, SB_RULE_OVERRIDE_REQUIRED, msg.to_string());
        }
        if let Some(cwd) = request.try_get_cwd() {
            let cwd_dec: SandboxDecision =
                Self::eval_path(policy, backend, cwd, SandboxAccessKind::Read);
            if !cwd_dec.is_allowed() {
                return cwd_dec;
            }
        }
        for rp in request.get_read_paths() {
            let dec: SandboxDecision =
                Self::eval_path(policy, backend, rp, SandboxAccessKind::Read);
            if !dec.is_allowed() {
                return dec;
            }
        }
        for wp in request.get_write_paths() {
            let dec: SandboxDecision =
                Self::eval_path(policy, backend, wp, SandboxAccessKind::Write);
            if !dec.is_allowed() {
                return dec;
            }
        }
        if policy.get_mode() == SandboxMode::Disabled {
            return SandboxDecision::allow(backend, None, Vec::new());
        }
        if policy.is_unrestricted() {
            let joined_full: String = request.audit_target();
            if let Some(deny) = Self::check_dangerous_patterns(policy, backend, &joined_full) {
                return deny;
            }
            return SandboxDecision::allow(backend, None, Vec::new());
        }
        let mut warnings: Vec<String> = Vec::new();
        if request.get_use_shell() {
            return Self::eval_shell_line(policy, backend, program_trimmed, &mut warnings);
        }
        let cmd_name: String = normalize_command_name(program_trimmed);
        if is_shell_wrapper(&cmd_name) {
            if policy.get_mode() == SandboxMode::Restricted {
                return SandboxDecision::deny(
                    backend,
                    SB_RULE_SHELL_INJECTION,
                    SB_ERR_NO_SHELL_RESTRICTED.to_string(),
                );
            }
            if let Some(payload) = extract_shell_wrapper_payload(request.get_args()) {
                return Self::eval_shell_line(policy, backend, payload, &mut warnings);
            }
        }
        let joined: String = request.audit_target();
        if let Some(deny) = Self::check_dangerous_patterns(policy, backend, &joined) {
            return deny;
        }
        let is_readonly_git: bool = cmd_name == GIT_BIN
            && policy.get_mode() == SandboxMode::ReadOnly
            && Self::is_read_only_git_invocation(request.get_args());
        if let Some(deny) = Self::check_command_name(policy, backend, &cmd_name)
            && !(is_readonly_git && deny.get_rule() == SB_RULE_READ_ONLY)
        {
            return deny;
        }
        if let Some(deny) = Self::check_network_command(
            policy,
            backend,
            &cmd_name,
            request.get_args(),
            &mut warnings,
        ) {
            return deny;
        }
        for arg in request.get_args() {
            if let Some(path_str) = extract_path_like_arg(arg) {
                let dec: SandboxDecision = Self::eval_path(
                    policy,
                    backend,
                    Path::new(path_str),
                    SandboxAccessKind::Read,
                );
                if !dec.is_allowed() {
                    return dec;
                }
            }
        }
        SandboxDecision::allow(backend, None, warnings)
    }

    /// Evaluates a raw shell command line for injection tokens, dangerous patterns, subcommands, and redirection targets.
    ///
    /// # Arguments
    ///
    /// - `&SandboxPolicy` - Policy to enforce.
    /// - `SandboxBackend` - Active backend.
    /// - `&str` - Raw shell command text.
    /// - `&mut Vec<String>` - Accumulator for advisory warnings.
    ///
    /// # Returns
    ///
    /// - `SandboxDecision` - Structured decision.
    #[must_use]
    fn eval_shell_line(
        policy: &SandboxPolicy,
        backend: SandboxBackend,
        line: &str,
        warnings: &mut Vec<String>,
    ) -> SandboxDecision {
        if policy.get_mode() == SandboxMode::Restricted {
            return SandboxDecision::deny(
                backend,
                SB_RULE_SHELL_INJECTION,
                SB_ERR_NO_SHELL_RESTRICTED.to_string(),
            );
        }
        let trimmed: &str = line.trim();
        if trimmed.is_empty() {
            return SandboxDecision::deny(backend, SB_RULE_EMPTY_CMD, SB_ERR_EMPTY_CMD.to_string());
        }
        if trimmed.as_bytes().contains(&SB_NUL_BYTE) {
            return SandboxDecision::deny(backend, SB_RULE_NULL_BYTE, SB_ERR_NUL_BYTE.to_string());
        }
        if matches!(
            policy.get_mode(),
            SandboxMode::ReadOnly | SandboxMode::Restricted
        ) {
            if let Some(tok) = find_shell_injection_token(trimmed) {
                return SandboxDecision::deny(
                    backend,
                    SB_RULE_SHELL_INJECTION,
                    format!("forbidden shell injection token `{tok}` detected"),
                );
            }
            if policy.get_mode() == SandboxMode::ReadOnly {
                for op in SB_READ_ONLY_SHELL_OPS {
                    if trimmed.contains(op) {
                        return SandboxDecision::deny(
                            backend,
                            SB_RULE_READ_ONLY,
                            SB_ERR_READ_ONLY_SHELL_OP.to_string(),
                        );
                    }
                }
            }
        }
        if let Some(deny) = Self::check_dangerous_patterns(policy, backend, trimmed) {
            return deny;
        }
        let unrestricted: bool = policy.is_unrestricted();
        let words: Vec<String> = split_shell_tokens(trimmed);
        let mut expect_cmd: bool = true;
        let mut expect_write_target: bool = false;
        let mut active_cmd: String = String::new();
        let mut active_args: Vec<String> = Vec::new();
        for word in &words {
            if expect_write_target {
                if !is_safe_device_path(word) {
                    let dec: SandboxDecision =
                        Self::eval_path(policy, backend, Path::new(word), SandboxAccessKind::Write);
                    if !dec.is_allowed() {
                        return dec;
                    }
                }
                expect_write_target = false;
                continue;
            }
            if word == ">"
                || word == ">>"
                || word == "1>"
                || word == "2>"
                || word == "&>"
                || word == "1>>"
                || word == "2>>"
                || word == "&>>"
            {
                expect_write_target = true;
                continue;
            }
            if let Some(attached_target) = extract_attached_redirection_target(word) {
                if !attached_target.is_empty() && !is_safe_device_path(attached_target) {
                    let dec: SandboxDecision = Self::eval_path(
                        policy,
                        backend,
                        Path::new(attached_target),
                        SandboxAccessKind::Write,
                    );
                    if !dec.is_allowed() {
                        return dec;
                    }
                }
                continue;
            }
            if word == "&&" || word == "||" || word == "|" || word == ";" || word == "\n" {
                if !active_cmd.is_empty()
                    && let Some(deny) = Self::check_network_command(
                        policy,
                        backend,
                        &active_cmd,
                        &active_args,
                        warnings,
                    )
                {
                    return deny;
                }
                active_cmd.clear();
                active_args.clear();
                expect_cmd = true;
                continue;
            }
            if expect_cmd {
                if is_shell_env_assignment(word) {
                    continue;
                }
                let cmd_name: String = normalize_command_name(word);
                if SB_SHELL_KEYWORDS.contains(&cmd_name.as_str()) {
                    continue;
                }
                if !unrestricted
                    && (cmd_name == SB_SHELL_EVAL_PREFIX || cmd_name == SB_SHELL_EXEC_PREFIX)
                {
                    return SandboxDecision::deny(
                        backend,
                        SB_RULE_SHELL_INJECTION,
                        format!("forbidden shell builtin `{cmd_name}`"),
                    );
                }
                if let Some(deny) = Self::check_command_name(policy, backend, &cmd_name) {
                    return deny;
                }
                active_cmd = cmd_name;
                expect_cmd = false;
            } else {
                if let Some(inner_sub) = word.strip_prefix("$(") {
                    let inner_cmd: String = normalize_command_name(inner_sub.trim_end_matches(')'));
                    if !inner_cmd.is_empty() {
                        if !unrestricted
                            && (inner_cmd == SB_SHELL_EVAL_PREFIX
                                || inner_cmd == SB_SHELL_EXEC_PREFIX)
                        {
                            return SandboxDecision::deny(
                                backend,
                                SB_RULE_SHELL_INJECTION,
                                format!("forbidden shell builtin `{inner_cmd}`"),
                            );
                        }
                        if let Some(deny) = Self::check_command_name(policy, backend, &inner_cmd) {
                            return deny;
                        }
                    }
                } else {
                    let cleaned_word: &str = if word.ends_with(')') && !word.contains('(') {
                        word.trim_end_matches(')')
                    } else {
                        word.as_str()
                    };
                    if let Some(path_str) = extract_path_like_arg(cleaned_word) {
                        let dec: SandboxDecision = Self::eval_path(
                            policy,
                            backend,
                            Path::new(path_str),
                            SandboxAccessKind::Read,
                        );
                        if !dec.is_allowed() {
                            return dec;
                        }
                    }
                }
                active_args.push(word.clone());
            }
        }
        if !active_cmd.is_empty()
            && let Some(deny) =
                Self::check_network_command(policy, backend, &active_cmd, &active_args, warnings)
        {
            return deny;
        }
        SandboxDecision::allow(backend, None, warnings.clone())
    }

    /// Checks whether a direct `git` argument list invokes only a read-only inspection subcommand (never `clone`, `commit`, or `-c` overrides).
    ///
    /// # Arguments
    ///
    /// - `&[String]` - Argument vector passed to `git`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the first non-flag subcommand is a known read-only Git query.
    #[must_use]
    fn is_read_only_git_invocation(args: &[String]) -> bool {
        let mut idx: usize = 0;
        while idx < args.len() {
            let tok: &str = args[idx].as_str();
            if tok == "-C" {
                idx += 2;
                continue;
            }
            if tok.starts_with('-') {
                return false;
            }
            return tok == GIT_SUBCMD_STATUS
                || tok == GIT_SUBCMD_DIFF
                || tok == GIT_SUBCMD_LOG
                || tok == GIT_SUBCMD_SHOW
                || tok == GIT_SUBCMD_REV_PARSE;
        }
        false
    }

    /// Checks a command basename against deny lists, allow lists, and read-only rules.
    ///
    /// # Arguments
    ///
    /// - `&SandboxPolicy` - Policy to enforce.
    /// - `SandboxBackend` - Active backend.
    /// - `&str` - Normalized lowercased command basename.
    ///
    /// # Returns
    ///
    /// - `Option<SandboxDecision>` - `Some(deny)` if blocked, `None` when allowed.
    #[must_use]
    fn check_command_name(
        policy: &SandboxPolicy,
        backend: SandboxBackend,
        cmd_name: &str,
    ) -> Option<SandboxDecision> {
        if policy.is_unrestricted() {
            return None;
        }
        if policy
            .get_denied_commands()
            .iter()
            .any(|d: &String| normalize_command_name(d) == cmd_name)
        {
            return Some(SandboxDecision::deny(
                backend,
                SB_RULE_CMD_DENIED,
                format!("command `{cmd_name}` is denied by sandbox policy"),
            ));
        }
        let allowlist: &[String] = policy.get_allowed_commands();
        if policy.get_mode() == SandboxMode::Restricted {
            if allowlist.is_empty() {
                return Some(SandboxDecision::deny(
                    backend,
                    SB_RULE_CMD_NOT_ALLOWED,
                    SB_ERR_RESTRICTED_EMPTY.to_string(),
                ));
            }
            if !allowlist
                .iter()
                .any(|a: &String| normalize_command_name(a) == cmd_name)
            {
                return Some(SandboxDecision::deny(
                    backend,
                    SB_RULE_CMD_NOT_ALLOWED,
                    format!("command `{cmd_name}` is not in allowed_commands"),
                ));
            }
            return None;
        }
        if !allowlist.is_empty()
            && !allowlist
                .iter()
                .any(|a: &String| normalize_command_name(a) == cmd_name)
        {
            return Some(SandboxDecision::deny(
                backend,
                SB_RULE_CMD_NOT_ALLOWED,
                format!("command `{cmd_name}` is not in allowed_commands"),
            ));
        }
        if policy.get_mode() == SandboxMode::ReadOnly && !is_builtin_read_only_command(cmd_name) {
            return Some(SandboxDecision::deny(
                backend,
                SB_RULE_READ_ONLY,
                SB_ERR_READ_ONLY_CMD.to_string(),
            ));
        }
        None
    }

    /// Checks a command string against default and caller-supplied dangerous substrings.
    ///
    /// # Arguments
    ///
    /// - `&SandboxPolicy` - Policy supplying extra deny patterns.
    /// - `SandboxBackend` - Active backend.
    /// - `&str` - Joined command line text.
    ///
    /// # Returns
    ///
    /// - `Option<SandboxDecision>` - `Some(deny)` when matched.
    #[must_use]
    fn check_dangerous_patterns(
        policy: &SandboxPolicy,
        backend: SandboxBackend,
        command_text: &str,
    ) -> Option<SandboxDecision> {
        let lower: String = command_text.to_ascii_lowercase();
        if policy.get_mode() != SandboxMode::FullAccess {
            for pat in SB_DEFAULT_DANGEROUS_PATTERNS {
                if lower.contains(pat) {
                    return Some(SandboxDecision::deny(
                        backend,
                        SB_RULE_DANGEROUS_PATTERN,
                        format!("command matches dangerous pattern `{pat}`"),
                    ));
                }
            }
        }
        for pat in policy.get_denied_patterns() {
            let pat_lower: String = pat.trim().to_ascii_lowercase();
            if !pat_lower.is_empty() && lower.contains(&pat_lower) {
                return Some(SandboxDecision::deny(
                    backend,
                    SB_RULE_DANGEROUS_PATTERN,
                    format!("command matches denied pattern `{pat}`"),
                ));
            }
        }
        None
    }

    /// Validates network-client commands and any URL hosts in `args` against `effective_network()`.
    ///
    /// # Arguments
    ///
    /// - `&SandboxPolicy` - Policy supplying network egress rules.
    /// - `SandboxBackend` - Active backend.
    /// - `&str` - Normalized command basename.
    /// - `&[String]` - Command arguments.
    /// - `&mut Vec<String>` - Advisory warnings accumulator.
    ///
    /// # Returns
    ///
    /// - `Option<SandboxDecision>` - `Some(deny)` when network egress is disallowed.
    #[must_use]
    fn check_network_command(
        policy: &SandboxPolicy,
        backend: SandboxBackend,
        cmd_name: &str,
        args: &[String],
        warnings: &mut Vec<String>,
    ) -> Option<SandboxDecision> {
        let network: SandboxNetworkPolicy = policy.effective_network();
        if matches!(network, SandboxNetworkPolicy::AllowAll) {
            return None;
        }
        let is_net_cmd: bool = SB_NETWORK_COMMANDS.contains(&cmd_name);
        if is_net_cmd && matches!(network, SandboxNetworkPolicy::DenyAll) {
            return Some(SandboxDecision::deny(
                backend,
                SB_RULE_NETWORK_DENIED,
                SB_ERR_NETWORK_DENIED.to_string(),
            ));
        }
        for arg in args {
            if let Some(host) = extract_url_host(arg)
                && !network.allows_host(&host)
            {
                return Some(SandboxDecision::deny(
                    backend,
                    SB_RULE_HOST_NOT_ALLOWED,
                    format!("egress host `{host}` is not allowed by network policy"),
                ));
            }
        }
        if is_net_cmd
            && matches!(network, SandboxNetworkPolicy::AllowHosts(_))
            && !warnings
                .iter()
                .any(|w: &String| w == SB_WARN_ALLOW_HOSTS_ADVISORY)
        {
            warnings.push(SB_WARN_ALLOW_HOSTS_ADVISORY.to_string());
        }
        None
    }

    /// Collects canonicalized explicit and default-denied paths for OS wrapper profile generation.
    ///
    /// # Arguments
    ///
    /// - `&SandboxPolicy` - Active policy.
    /// - `&Path` - Canonicalized workspace root.
    ///
    /// # Returns
    ///
    /// - `Vec<PathBuf>` - Deduplicated sorted denied paths.
    #[must_use]
    fn collect_denied_paths(policy: &SandboxPolicy, canonical_workspace: &Path) -> Vec<PathBuf> {
        let mut seen: HashSet<PathBuf> = HashSet::new();
        for path in policy.get_denied_paths() {
            if let Ok(canon) = canonicalize_with_leaf(canonical_workspace, path) {
                let _: bool = seen.insert(canon);
            }
        }
        if policy.get_enforce_sensitive_defaults() {
            for abs in SB_DEFAULT_DENIED_ABS_PATHS {
                let _: bool = seen.insert(PathBuf::from(abs));
            }
            if let Some(data_dir) = resolve_agent_data_dir() {
                let _: bool = seen.insert(data_dir);
            }
            let _: bool = seen.insert(canonical_workspace.join(SB_GIT_HOOKS_REL));
            for extra in policy
                .get_allowed_read_paths()
                .iter()
                .chain(policy.get_allowed_write_paths().iter())
            {
                if let Ok(canon) = canonicalize_with_leaf(canonical_workspace, extra) {
                    let _: bool = seen.insert(canon.join(SB_GIT_HOOKS_REL));
                }
            }
            if let Some(home) = resolve_home_dir() {
                let base_home: PathBuf =
                    canonicalize_with_leaf(&home, Path::new("")).unwrap_or(home);
                for sub in SB_DEFAULT_DENIED_HOME_SUBPATHS {
                    let _: bool = seen.insert(base_home.join(sub));
                }
            }
        }
        let mut out: Vec<PathBuf> = seen.into_iter().collect();
        out.sort();
        out
    }

    /// Builds the ordered `bwrap` argument vector with namespace isolation, bind mounts, denied-path masking, and optional `prlimit`.
    ///
    /// # Arguments
    ///
    /// - `&SandboxPolicy` - Active policy.
    /// - `&SandboxCapabilities` - Probed capabilities (used to detect `prlimit`).
    /// - `SandboxBackend` - Active backend used for fail-closed error decisions.
    /// - `&Path` - Canonicalized workspace root.
    /// - `&Path` - Canonicalized child working directory.
    /// - `&str` - Target program to execute inside the container.
    /// - `&[String]` - Target program arguments.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<String>, SandboxDecision>` - Argument list for `bwrap` or fail-closed denial.
    fn build_bwrap_args(
        policy: &SandboxPolicy,
        capabilities: &SandboxCapabilities,
        backend: SandboxBackend,
        canonical_workspace: &Path,
        working_dir: &Path,
        inner_program: &str,
        inner_args: &[String],
    ) -> Result<Vec<String>, SandboxDecision> {
        let mut args: Vec<String> = to_owned_list(&SB_BWRAP_BASE_FLAGS);
        match policy.effective_network() {
            SandboxNetworkPolicy::DenyAll => args.push(SB_BWRAP_UNSHARE_NET.to_string()),
            SandboxNetworkPolicy::LoopbackOnly => {
                return Err(SandboxDecision::deny(
                    backend,
                    SB_RULE_NETWORK_DENIED,
                    SB_ERR_BWRAP_LOOPBACK_UNSUPPORTED.to_string(),
                ));
            }
            SandboxNetworkPolicy::AllowHosts(_) => {
                return Err(SandboxDecision::deny(
                    backend,
                    SB_RULE_NETWORK_DENIED,
                    SB_ERR_ALLOW_HOSTS_UNSUPPORTED.to_string(),
                ));
            }
            SandboxNetworkPolicy::AllowAll => {}
        }
        for dir in SB_BWRAP_RO_SYSTEM_DIRS {
            args.push(SB_BWRAP_RO_BIND_TRY.to_string());
            args.push(dir.to_string());
            args.push(dir.to_string());
        }
        args.push(SB_BWRAP_DEV.to_string());
        args.push(SB_PATH_DEV.to_string());
        args.push(SB_BWRAP_PROC.to_string());
        args.push(SB_PATH_PROC.to_string());
        args.push(SB_BWRAP_TMPFS.to_string());
        args.push(SB_PATH_TMP.to_string());
        let ws_str: String = canonical_workspace.to_string_lossy().into_owned();
        let ws_flag: &'static str = if matches!(
            policy.get_mode(),
            SandboxMode::WorkspaceWrite | SandboxMode::FullAccess
        ) {
            SB_BWRAP_BIND
        } else {
            SB_BWRAP_RO_BIND
        };
        args.push(ws_flag.to_string());
        args.push(ws_str.clone());
        args.push(ws_str);
        let mut mounted_roots: Vec<PathBuf> = vec![canonical_workspace.to_path_buf()];
        for extra in policy.get_allowed_read_paths() {
            if let Ok(canon) = canonicalize_with_leaf(canonical_workspace, extra) {
                let s: String = canon.to_string_lossy().into_owned();
                args.push(SB_BWRAP_RO_BIND_TRY.to_string());
                args.push(s.clone());
                args.push(s);
                mounted_roots.push(canon);
            }
        }
        if matches!(
            policy.get_mode(),
            SandboxMode::WorkspaceWrite | SandboxMode::FullAccess
        ) {
            for extra in policy.get_allowed_write_paths() {
                if let Ok(canon) = canonicalize_with_leaf(canonical_workspace, extra) {
                    let s: String = canon.to_string_lossy().into_owned();
                    args.push(SB_BWRAP_BIND_TRY.to_string());
                    args.push(s.clone());
                    args.push(s);
                    mounted_roots.push(canon);
                }
            }
        }
        let mut masked_paths: HashSet<PathBuf> = HashSet::new();
        for denied in Self::collect_denied_paths(policy, canonical_workspace) {
            let under_mounted: bool = mounted_roots
                .iter()
                .any(|root: &PathBuf| path_starts_with_normalized(&denied, root));
            if under_mounted && masked_paths.insert(denied.clone()) {
                Self::append_bwrap_mask(&denied, &mut args);
            }
        }
        if policy.get_enforce_sensitive_defaults() {
            for root in &mounted_roots {
                let git_cfg: PathBuf = root.join(SB_GIT_CONFIG_REL);
                if let Ok(meta) = fs::symlink_metadata(&git_cfg)
                    && meta.is_file()
                    && masked_paths.insert(git_cfg.clone())
                {
                    let s: String = git_cfg.to_string_lossy().into_owned();
                    args.push(SB_BWRAP_RO_BIND.to_string());
                    args.push(s.clone());
                    args.push(s);
                }
                if let Ok(entries) = fs::read_dir(root) {
                    for entry in entries.flatten() {
                        let name: String = entry.file_name().to_string_lossy().to_ascii_lowercase();
                        let is_safe_dotenv: bool =
                            SB_DOTENV_SAFE_EXEMPTIONS.contains(&name.as_str());
                        if !is_safe_dotenv
                            && (name == SB_DOTENV_NAME || name.starts_with(SB_DOTENV_PREFIX))
                            && masked_paths.insert(entry.path())
                        {
                            Self::append_bwrap_mask(&entry.path(), &mut args);
                        }
                    }
                }
            }
        }
        args.push(SB_BWRAP_CHDIR.to_string());
        args.push(working_dir.to_string_lossy().into_owned());
        args.push("--".to_string());
        if capabilities.get_has_prlimit() && Self::has_any_rlimit(policy.get_limits()) {
            Self::append_prlimit_command(
                policy.get_limits(),
                &capabilities.prlimit_program(),
                inner_program,
                inner_args,
                &mut args,
            );
        } else {
            args.push(inner_program.to_string());
            args.extend(inner_args.iter().cloned());
        }
        Ok(args)
    }

    /// Masks an existing denied file or directory inside a `bwrap` mount namespace.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Canonicalized denied path located inside a mounted root.
    /// - `&mut Vec<String>` - Output `bwrap` argument list.
    fn append_bwrap_mask(denied: &Path, args: &mut Vec<String>) {
        if let Ok(meta) = fs::symlink_metadata(denied) {
            let s: String = denied.to_string_lossy().into_owned();
            if meta.is_dir() {
                args.push(SB_BWRAP_TMPFS.to_string());
                args.push(s);
            } else {
                args.push(SB_BWRAP_RO_BIND.to_string());
                args.push(SB_PATH_DEV_NULL.to_string());
                args.push(s);
            }
        }
    }

    /// Reports whether any Linux `prlimit`-enforceable resource cap is non-zero.
    ///
    /// # Arguments
    ///
    /// - `&SandboxResourceLimits` - Limits struct to inspect.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one rlimit is non-zero.
    #[must_use]
    fn has_any_rlimit(limits: &SandboxResourceLimits) -> bool {
        limits.get_max_memory_mb() > 0
            || limits.get_max_cpu_secs() > 0
            || limits.get_max_open_files() > 0
            || limits.get_max_procs() > 0
    }

    /// Appends `prlimit` CLI flags for each non-zero resource cap.
    ///
    /// # Arguments
    ///
    /// - `&SandboxResourceLimits` - Limits struct to encode.
    /// - `&mut Vec<String>` - Output argument vector.
    fn append_prlimit_flags(limits: &SandboxResourceLimits, out: &mut Vec<String>) {
        if limits.get_max_memory_mb() > 0 {
            let bytes: u64 = limits.get_max_memory_mb().saturating_mul(SB_BYTES_PER_MIB);
            out.push(format!("--as={bytes}"));
        }
        if limits.get_max_cpu_secs() > 0 {
            out.push(format!("--cpu={}", limits.get_max_cpu_secs()));
        }
        if limits.get_max_open_files() > 0 {
            out.push(format!("--nofile={}", limits.get_max_open_files()));
        }
        if limits.get_max_procs() > 0 {
            out.push(format!("--nproc={}", limits.get_max_procs()));
        }
    }

    /// Appends a full `prlimit [flags] -- <program> <args...>` command segment into `out`.
    ///
    /// # Arguments
    ///
    /// - `&SandboxResourceLimits` - Limits struct to encode.
    /// - `&str` - `prlimit` executable path or name.
    /// - `&str` - Wrapped program.
    /// - `&[String]` - Wrapped arguments.
    /// - `&mut Vec<String>` - Output argument vector.
    fn append_prlimit_command(
        limits: &SandboxResourceLimits,
        prlimit_bin: &str,
        inner_program: &str,
        inner_args: &[String],
        out: &mut Vec<String>,
    ) {
        out.push(prlimit_bin.to_string());
        Self::append_prlimit_flags(limits, out);
        out.push("--".to_string());
        out.push(inner_program.to_string());
        out.extend(inner_args.iter().cloned());
    }

    /// Acquires the write lock and appends one bounded audit entry.
    ///
    /// # Arguments
    ///
    /// - `&str` - Action category label.
    /// - `&str` - Evaluated target summary.
    /// - `&SandboxDecision` - Decision being logged.
    /// - `Option<i32>` - Optional exit code.
    /// - `u64` - Elapsed execution milliseconds.
    /// - `bool` - Whether execution timed out.
    fn record_audit(
        &self,
        action: &str,
        target: &str,
        decision: &SandboxDecision,
        exit_code: Option<i32>,
        elapsed_ms: u64,
        timed_out: bool,
    ) {
        let Self { inner } = self;
        let mut guard: RwLockWriteGuard<'_, SandboxEngineState> = safe_rwlock_write(inner);
        Self::record_audit_locked(
            &mut guard, action, target, decision, exit_code, elapsed_ms, timed_out,
        );
    }

    /// Appends one entry into the bounded audit ring buffer while holding the engine write lock.
    ///
    /// # Arguments
    ///
    /// - `&mut SandboxEngineState` - Locked engine state.
    /// - `&str` - Action category label.
    /// - `&str` - Evaluated target summary.
    /// - `&SandboxDecision` - Decision being logged.
    /// - `Option<i32>` - Optional exit code.
    /// - `u64` - Elapsed execution milliseconds.
    /// - `bool` - Whether execution timed out.
    fn record_audit_locked(
        state: &mut SandboxEngineState,
        action: &str,
        target: &str,
        decision: &SandboxDecision,
        exit_code: Option<i32>,
        elapsed_ms: u64,
        timed_out: bool,
    ) {
        if decision.is_allowed() {
            state.total_allowed = state.total_allowed.saturating_add(1);
        } else {
            state.total_denied = state.total_denied.saturating_add(1);
        }
        let seq: u64 = state.next_seq;
        state.next_seq = state.next_seq.saturating_add(1);
        let cap: usize = state.policy.get_audit_capacity();
        if cap == 0 {
            state.audit.clear();
            return;
        }
        state.audit.push_back(SandboxAuditEntry {
            seq,
            timestamp_ms: sandbox_now_ms(),
            action: action.to_string(),
            target: target.to_string(),
            verdict: decision.get_verdict(),
            mode: state.policy.get_mode(),
            backend: decision.get_backend(),
            isolation_level: decision.get_isolation_level(),
            rule: decision.get_rule().clone(),
            reason: decision.get_reason().clone(),
            exit_code,
            elapsed_ms,
            timed_out,
        });
        while state.audit.len() > cap {
            let _: Option<SandboxAuditEntry> = state.audit.pop_front();
        }
    }

    /// Returns the last `limit` audit entries in ascending sequence order.
    ///
    /// # Arguments
    ///
    /// - `&VecDeque<SandboxAuditEntry>` - Audit ring buffer.
    /// - `usize` - Maximum number of entries to clone.
    ///
    /// # Returns
    ///
    /// - `Vec<SandboxAuditEntry>` - Cloned tail entries.
    #[must_use]
    fn tail_audit(audit: &VecDeque<SandboxAuditEntry>, limit: usize) -> Vec<SandboxAuditEntry> {
        if limit == 0 || audit.is_empty() {
            return Vec::new();
        }
        let skip: usize = audit.len().saturating_sub(limit);
        audit.iter().skip(skip).cloned().collect()
    }
}
