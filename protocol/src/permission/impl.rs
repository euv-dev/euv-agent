use super::*;

/// Behavioral methods for [`PermissionMode`].
impl PermissionMode {
    /// Parses loose user or mainstream CLI mode identifiers into a [`PermissionMode`].
    ///
    /// # Arguments
    ///
    /// - `&str` - User input or mainstream CLI permission flag value.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed mode variant if recognized.
    #[must_use]
    pub fn from_str_loose(raw: &str) -> Option<Self> {
        let normalized: String = raw.trim().to_ascii_lowercase();
        match normalized.as_str() {
            PERM_KEY_ASK | PERM_KEY_ASK_ALWAYS | PERM_KEY_DEFAULT => Some(Self::AskAlways),
            PERM_KEY_PLAN | PERM_KEY_PLAN_READ_ONLY => Some(Self::PlanReadOnly),
            PERM_KEY_ACCEPT_EDITS
            | PERM_KEY_ACCEPT_EDITS_SNAKE
            | PERM_KEY_EDITS
            | PERM_KEY_ACCEPT_EDITS_CAMEL
            | PERM_KEY_AUTO_EDIT => Some(Self::AcceptEdits),
            PERM_KEY_AUTO | PERM_KEY_AUTO_SAFE | PERM_KEY_FULL_AUTO => Some(Self::AutoSafe),
            PERM_KEY_YOLO
            | PERM_KEY_BYPASS
            | PERM_KEY_BYPASS_PERMISSIONS
            | PERM_KEY_BYPASS_CAMEL
            | FLAG_CLAUDE_DANGEROUS_SKIP
            | FLAG_CODEX_DANGEROUS_BYPASS => Some(Self::Yolo),
            _ => None,
        }
    }

    /// Returns the human-readable UI badge label for this mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Concise display label.
    #[must_use]
    pub fn display_label(&self) -> &'static str {
        match self {
            Self::AskAlways => PERM_LABEL_ASK_ALWAYS,
            Self::PlanReadOnly => PERM_LABEL_PLAN_READ_ONLY,
            Self::AcceptEdits => PERM_LABEL_ACCEPT_EDITS,
            Self::AutoSafe => PERM_LABEL_AUTO_SAFE,
            Self::Yolo => PERM_LABEL_YOLO,
        }
    }

    /// Returns `true` when this mode is [`PermissionMode::Yolo`].
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for YOLO mode.
    #[must_use]
    pub fn is_yolo(&self) -> bool {
        matches!(self, Self::Yolo)
    }

    /// Translates this permission mode into the exact CLI arguments expected by `harness`.
    ///
    /// # Arguments
    ///
    /// - `AgentHarnessKind` - Mainstream CLI harness target.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Ordered CLI flags aligned with the target agent harness.
    #[must_use]
    pub fn to_cli_flags(&self, harness: AgentHarnessKind) -> Vec<String> {
        match harness {
            AgentHarnessKind::Native => Vec::new(),
            AgentHarnessKind::ClaudeCode => match self {
                Self::Yolo => vec![
                    FLAG_CLAUDE_DANGEROUS_SKIP.to_string(),
                    FLAG_CLAUDE_PERMISSION_MODE.to_string(),
                    VAL_CLAUDE_BYPASS.to_string(),
                ],
                Self::PlanReadOnly => vec![
                    FLAG_CLAUDE_PERMISSION_MODE.to_string(),
                    PERM_KEY_PLAN.to_string(),
                ],
                Self::AcceptEdits => vec![
                    FLAG_CLAUDE_PERMISSION_MODE.to_string(),
                    VAL_CLAUDE_ACCEPT_EDITS.to_string(),
                ],
                Self::AskAlways | Self::AutoSafe => vec![
                    FLAG_CLAUDE_PERMISSION_MODE.to_string(),
                    PERM_KEY_DEFAULT.to_string(),
                ],
            },
            AgentHarnessKind::Codex => match self {
                Self::Yolo => vec![FLAG_CODEX_DANGEROUS_BYPASS.to_string()],
                Self::AutoSafe => vec![FLAG_CODEX_FULL_AUTO.to_string()],
                Self::PlanReadOnly => vec![
                    FLAG_CODEX_SANDBOX.to_string(),
                    VAL_CODEX_READ_ONLY.to_string(),
                    FLAG_CODEX_ASK_APPROVAL.to_string(),
                    VAL_CODEX_ON_REQUEST.to_string(),
                ],
                Self::AcceptEdits => vec![
                    FLAG_CODEX_SANDBOX.to_string(),
                    VAL_CODEX_WORKSPACE_WRITE.to_string(),
                    FLAG_CODEX_ASK_APPROVAL.to_string(),
                    VAL_CODEX_ON_FAILURE.to_string(),
                ],
                Self::AskAlways => vec![
                    FLAG_CODEX_ASK_APPROVAL.to_string(),
                    VAL_CODEX_UNTRUSTED.to_string(),
                ],
            },
            AgentHarnessKind::GeminiCli => match self {
                Self::Yolo => vec![
                    FLAG_YOLO.to_string(),
                    FLAG_GEMINI_APPROVAL_MODE.to_string(),
                    PERM_KEY_YOLO.to_string(),
                ],
                Self::AcceptEdits => vec![
                    FLAG_GEMINI_APPROVAL_MODE.to_string(),
                    PERM_KEY_AUTO_EDIT.to_string(),
                ],
                Self::AskAlways | Self::PlanReadOnly | Self::AutoSafe => vec![
                    FLAG_GEMINI_APPROVAL_MODE.to_string(),
                    PERM_KEY_DEFAULT.to_string(),
                ],
            },
            AgentHarnessKind::Antigravity => match self {
                Self::Yolo => vec![FLAG_YOLO.to_string()],
                Self::PlanReadOnly => vec![FLAG_AGY_MODE.to_string(), PERM_KEY_PLAN.to_string()],
                Self::AcceptEdits => vec![
                    FLAG_AGY_APPROVAL.to_string(),
                    PERM_KEY_ACCEPT_EDITS.to_string(),
                ],
                Self::AutoSafe => vec![FLAG_AGY_APPROVAL.to_string(), PERM_KEY_AUTO.to_string()],
                Self::AskAlways => vec![FLAG_AGY_APPROVAL.to_string(), PERM_KEY_ASK.to_string()],
            },
            AgentHarnessKind::OpenCode => match self {
                Self::Yolo => vec![FLAG_YOLO.to_string()],
                Self::PlanReadOnly => vec![FLAG_OPENCODE_PLAN.to_string()],
                Self::AskAlways | Self::AcceptEdits | Self::AutoSafe => Vec::new(),
            },
        }
    }
}

/// Behavioral methods for [`AgentHarnessKind`].
impl AgentHarnessKind {
    /// Parses a harness identifier string into an [`AgentHarnessKind`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Harness name string.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matched harness variant if recognized.
    #[must_use]
    pub fn from_str_loose(raw: &str) -> Option<Self> {
        let normalized: String = raw.trim().to_ascii_lowercase();
        match normalized.as_str() {
            HARNESS_BIN_NATIVE => Some(Self::Native),
            HARNESS_BIN_CLAUDE => Some(Self::ClaudeCode),
            HARNESS_BIN_CODEX => Some(Self::Codex),
            HARNESS_BIN_GEMINI => Some(Self::GeminiCli),
            HARNESS_BIN_AGY => Some(Self::Antigravity),
            HARNESS_BIN_OPENCODE => Some(Self::OpenCode),
            _ => None,
        }
    }

    /// Returns the CLI binary name corresponding to this harness.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Binary identifier string.
    #[must_use]
    pub fn binary_name(&self) -> &'static str {
        match self {
            Self::Native => HARNESS_BIN_NATIVE,
            Self::ClaudeCode => HARNESS_BIN_CLAUDE,
            Self::Codex => HARNESS_BIN_CODEX,
            Self::GeminiCli => HARNESS_BIN_GEMINI,
            Self::Antigravity => HARNESS_BIN_AGY,
            Self::OpenCode => HARNESS_BIN_OPENCODE,
        }
    }

    /// Returns the human-readable UI display label for this harness.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Display label string.
    #[must_use]
    pub fn display_label(&self) -> &'static str {
        match self {
            Self::Native => HARNESS_LABEL_NATIVE,
            Self::ClaudeCode => HARNESS_LABEL_CLAUDE,
            Self::Codex => HARNESS_LABEL_CODEX,
            Self::GeminiCli => HARNESS_LABEL_GEMINI,
            Self::Antigravity => HARNESS_LABEL_AGY,
            Self::OpenCode => HARNESS_LABEL_OPENCODE,
        }
    }
}

/// Behavioral methods for [`PermissionPolicy`].
impl PermissionPolicy {
    /// Creates a policy configured with `mode` and empty pattern lists.
    ///
    /// # Arguments
    ///
    /// - `PermissionMode` - Initial execution approval posture.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized permission policy instance.
    #[must_use]
    pub fn with_mode(mode: PermissionMode) -> Self {
        Self::new(
            mode,
            mode.is_yolo(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            1,
        )
    }

    /// Switches the active permission mode and updates the YOLO confirmation marker.
    ///
    /// # Arguments
    ///
    /// - `PermissionMode` - Next permission mode.
    pub fn switch_mode(&mut self, mode: PermissionMode) {
        self.set_mode(mode);
        self.set_yolo_confirmed(mode.is_yolo());
    }

    /// Toggles YOLO mode on or off, returning to `AutoSafe` when disabled.
    ///
    /// # Arguments
    ///
    /// - `Option<bool>` - Explicit target state, or `None` to flip the active state.
    ///
    /// # Returns
    ///
    /// - `PermissionMode` - Resulting active permission mode.
    pub fn toggle_yolo(&mut self, explicit: Option<bool>) -> PermissionMode {
        let enable: bool = explicit.unwrap_or(!self.get_mode().is_yolo());
        let next: PermissionMode = if enable {
            PermissionMode::Yolo
        } else {
            PermissionMode::AutoSafe
        };
        self.switch_mode(next);
        next
    }

    /// Evaluates whether an operation is allowed, gated for interactive confirmation, or denied, recording an audit entry.
    ///
    /// # Arguments
    ///
    /// - `OperationCategory` - Functional operation category.
    /// - `&str` - Command line, file path, or repository URL.
    /// - `&str` - Originating device identifier.
    /// - `&str` - Formatted timestamp string.
    ///
    /// # Returns
    ///
    /// - `(PermissionVerdict, Option<String>)` - Verdict plus an approval identifier when `RequireApproval` is returned.
    pub fn evaluate(
        &mut self,
        category: OperationCategory,
        target: &str,
        origin_device: &str,
        timestamp: &str,
    ) -> (PermissionVerdict, Option<String>) {
        let mode: PermissionMode = self.get_mode();
        let denied_match: bool = self
            .get_deny_patterns()
            .iter()
            .any(|pattern: &String| !pattern.is_empty() && target.contains(pattern.as_str()));
        let allow_match: bool = self
            .get_allow_patterns()
            .iter()
            .any(|pattern: &String| !pattern.is_empty() && target.contains(pattern.as_str()));
        let (verdict, summary): (PermissionVerdict, &str) = if mode.is_yolo() {
            (PermissionVerdict::Allow, REASON_YOLO_ALLOWED)
        } else if denied_match {
            (PermissionVerdict::Deny, REASON_DENY_PATTERN)
        } else if allow_match {
            (PermissionVerdict::Allow, REASON_POLICY_ALLOWED)
        } else {
            match mode {
                PermissionMode::PlanReadOnly => match category {
                    OperationCategory::ReadWorkspace
                    | OperationCategory::ListDirectory
                    | OperationCategory::SearchCode
                    | OperationCategory::GitRead
                    | OperationCategory::ShellReadOnly
                    | OperationCategory::NetworkPeer => {
                        (PermissionVerdict::Allow, REASON_POLICY_ALLOWED)
                    }
                    OperationCategory::EditFile
                    | OperationCategory::GitClone
                    | OperationCategory::GitWrite
                    | OperationCategory::ShellMutating
                    | OperationCategory::SwarmControl => {
                        (PermissionVerdict::Deny, REASON_PLAN_READ_ONLY)
                    }
                },
                PermissionMode::AskAlways => match category {
                    OperationCategory::ReadWorkspace
                    | OperationCategory::ListDirectory
                    | OperationCategory::SearchCode
                    | OperationCategory::GitRead
                    | OperationCategory::NetworkPeer => {
                        (PermissionVerdict::Allow, REASON_POLICY_ALLOWED)
                    }
                    OperationCategory::EditFile
                    | OperationCategory::GitClone
                    | OperationCategory::GitWrite
                    | OperationCategory::ShellReadOnly
                    | OperationCategory::ShellMutating
                    | OperationCategory::SwarmControl => {
                        (PermissionVerdict::RequireApproval, REASON_APPROVAL_REQUIRED)
                    }
                },
                PermissionMode::AcceptEdits => match category {
                    OperationCategory::ReadWorkspace
                    | OperationCategory::ListDirectory
                    | OperationCategory::SearchCode
                    | OperationCategory::EditFile
                    | OperationCategory::GitRead
                    | OperationCategory::ShellReadOnly
                    | OperationCategory::NetworkPeer => {
                        (PermissionVerdict::Allow, REASON_POLICY_ALLOWED)
                    }
                    OperationCategory::GitClone
                    | OperationCategory::GitWrite
                    | OperationCategory::ShellMutating
                    | OperationCategory::SwarmControl => {
                        (PermissionVerdict::RequireApproval, REASON_APPROVAL_REQUIRED)
                    }
                },
                PermissionMode::AutoSafe => match category {
                    OperationCategory::ReadWorkspace
                    | OperationCategory::ListDirectory
                    | OperationCategory::SearchCode
                    | OperationCategory::EditFile
                    | OperationCategory::GitRead
                    | OperationCategory::GitClone
                    | OperationCategory::ShellReadOnly
                    | OperationCategory::NetworkPeer
                    | OperationCategory::SwarmControl => {
                        (PermissionVerdict::Allow, REASON_POLICY_ALLOWED)
                    }
                    OperationCategory::GitWrite | OperationCategory::ShellMutating => {
                        (PermissionVerdict::RequireApproval, REASON_APPROVAL_REQUIRED)
                    }
                },
                PermissionMode::Yolo => (PermissionVerdict::Allow, REASON_YOLO_ALLOWED),
            }
        };
        let seq: u64 = self.get_next_seq();
        self.set_next_seq(seq.saturating_add(1));
        let mut audit_entry: PermissionAuditEntry = PermissionAuditEntry::new(
            seq,
            timestamp.to_string(),
            mode,
            category,
            target.to_string(),
            summary.to_string(),
            verdict,
        );
        audit_entry.set_origin_device(origin_device.to_string());
        let audit_log: &mut Vec<PermissionAuditEntry> = self.get_mut_audit_log();
        audit_log.push(audit_entry);
        if audit_log.len() > MAX_PERMISSION_AUDIT_LOG {
            let overflow: usize = audit_log.len() - MAX_PERMISSION_AUDIT_LOG;
            let _: Vec<PermissionAuditEntry> = audit_log.drain(0..overflow).collect();
        }
        let approval_id: Option<String> = if verdict == PermissionVerdict::RequireApproval {
            let id_str: String = format!("apr-{seq}");
            self.get_mut_pending().push(PendingApproval::new(
                id_str.clone(),
                category,
                target.to_string(),
                summary.to_string(),
                origin_device.to_string(),
                timestamp.to_string(),
            ));
            Some(id_str)
        } else {
            None
        };
        (verdict, approval_id)
    }

    /// Resolves and removes a pending approval request, optionally promoting the session to YOLO mode.
    ///
    /// # Arguments
    ///
    /// - `&str` - Pending approval identifier.
    /// - `bool` - When `true`, also switches the session into YOLO mode.
    ///
    /// # Returns
    ///
    /// - `Option<PendingApproval>` - Resolved approval record if present.
    pub fn resolve_pending(
        &mut self,
        approval_id: &str,
        promote_yolo: bool,
    ) -> Option<PendingApproval> {
        let pending_list: &mut Vec<PendingApproval> = self.get_mut_pending();
        let pos: usize = pending_list
            .iter()
            .position(|item: &PendingApproval| item.get_id() == approval_id)?;
        let item: PendingApproval = pending_list.remove(pos);
        if promote_yolo {
            self.switch_mode(PermissionMode::Yolo);
        }
        Some(item)
    }
}
