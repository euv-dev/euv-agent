/// Maximum number of permission audit log entries retained per session.
pub const MAX_PERMISSION_AUDIT_LOG: usize = 512;

/// Display label for strict ask-always permission mode.
pub const PERM_LABEL_ASK_ALWAYS: &str = "Ask Always";

/// Display label for read-only planning permission mode.
pub const PERM_LABEL_PLAN_READ_ONLY: &str = "Plan (Read-Only)";

/// Display label for accept-edits permission mode.
pub const PERM_LABEL_ACCEPT_EDITS: &str = "Accept Edits";

/// Display label for workspace-safe auto permission mode.
pub const PERM_LABEL_AUTO_SAFE: &str = "Auto Safe";

/// Display label for YOLO full auto-approval mode.
pub const PERM_LABEL_YOLO: &str = "YOLO (Auto-Approve All)";

/// Canonical identifier string for ask-always mode.
pub const PERM_KEY_ASK: &str = "ask";

/// Underscore alias for ask-always mode.
pub const PERM_KEY_ASK_ALWAYS: &str = "ask_always";

/// Alternate canonical identifier for ask-always mode.
pub const PERM_KEY_DEFAULT: &str = "default";

/// Canonical identifier string for read-only plan mode.
pub const PERM_KEY_PLAN: &str = "plan";

/// Underscore alias for read-only plan mode.
pub const PERM_KEY_PLAN_READ_ONLY: &str = "plan_read_only";

/// Canonical identifier string for accept-edits mode.
pub const PERM_KEY_ACCEPT_EDITS: &str = "accept-edits";

/// Underscore alias for accept-edits mode.
pub const PERM_KEY_ACCEPT_EDITS_SNAKE: &str = "accept_edits";

/// Short alias for accept-edits mode.
pub const PERM_KEY_EDITS: &str = "edits";

/// CamelCase alias for accept-edits mode (Claude Code convention).
pub const PERM_KEY_ACCEPT_EDITS_CAMEL: &str = "acceptedits";

/// Underscore alias for accept-edits mode (Gemini CLI convention).
pub const PERM_KEY_AUTO_EDIT: &str = "auto_edit";

/// Canonical identifier string for workspace-safe auto mode.
pub const PERM_KEY_AUTO: &str = "auto";

/// Underscore alias for workspace-safe auto mode.
pub const PERM_KEY_AUTO_SAFE: &str = "auto_safe";

/// Alias for workspace-safe full-auto mode (Codex convention).
pub const PERM_KEY_FULL_AUTO: &str = "full-auto";

/// Canonical identifier string for YOLO bypass mode.
pub const PERM_KEY_YOLO: &str = "yolo";

/// Alias for YOLO mode (Claude Code convention).
pub const PERM_KEY_BYPASS: &str = "bypass";

/// Full alias for YOLO bypass-permissions mode.
pub const PERM_KEY_BYPASS_PERMISSIONS: &str = "bypass-permissions";

/// Compact alias for Claude Code `bypassPermissions` mode.
pub const PERM_KEY_BYPASS_CAMEL: &str = "bypasspermissions";

/// Full Claude CLI YOLO flag string.
pub const FLAG_CLAUDE_DANGEROUS_SKIP: &str = "--dangerously-skip-permissions";

/// Claude CLI permission-mode flag name.
pub const FLAG_CLAUDE_PERMISSION_MODE: &str = "--permission-mode";

/// Claude CLI bypass permissions value.
pub const VAL_CLAUDE_BYPASS: &str = "bypassPermissions";

/// Claude CLI acceptEdits value.
pub const VAL_CLAUDE_ACCEPT_EDITS: &str = "acceptEdits";

/// Codex CLI full YOLO flag string.
pub const FLAG_CODEX_DANGEROUS_BYPASS: &str = "--dangerously-bypass-approvals-and-sandbox";

/// Codex CLI full-auto flag string.
pub const FLAG_CODEX_FULL_AUTO: &str = "--full-auto";

/// Codex CLI sandbox flag name.
pub const FLAG_CODEX_SANDBOX: &str = "--sandbox";

/// Codex CLI approval flag name.
pub const FLAG_CODEX_ASK_APPROVAL: &str = "--ask-for-approval";

/// Codex CLI read-only sandbox value.
pub const VAL_CODEX_READ_ONLY: &str = "read-only";

/// Codex CLI workspace-write sandbox value.
pub const VAL_CODEX_WORKSPACE_WRITE: &str = "workspace-write";

/// Codex CLI on-request approval value.
pub const VAL_CODEX_ON_REQUEST: &str = "on-request";

/// Codex CLI on-failure approval value.
pub const VAL_CODEX_ON_FAILURE: &str = "on-failure";

/// Codex CLI untrusted approval value.
pub const VAL_CODEX_UNTRUSTED: &str = "untrusted";

/// Gemini CLI YOLO flag string.
pub const FLAG_YOLO: &str = "--yolo";

/// Gemini CLI approval-mode flag name.
pub const FLAG_GEMINI_APPROVAL_MODE: &str = "--approval-mode";

/// Antigravity CLI mode flag name.
pub const FLAG_AGY_MODE: &str = "--mode";

/// Antigravity CLI approval flag name.
pub const FLAG_AGY_APPROVAL: &str = "--approval";

/// OpenCode CLI plan flag string.
pub const FLAG_OPENCODE_PLAN: &str = "--plan";

/// Harness executable name for native execution.
pub const HARNESS_BIN_NATIVE: &str = "native";

/// Harness executable name for Claude Code CLI.
pub const HARNESS_BIN_CLAUDE: &str = "claude";

/// Harness executable name for Codex CLI.
pub const HARNESS_BIN_CODEX: &str = "codex";

/// Harness executable name for Gemini CLI.
pub const HARNESS_BIN_GEMINI: &str = "gemini";

/// Harness executable name for Antigravity CLI.
pub const HARNESS_BIN_AGY: &str = "agy";

/// Harness executable name for OpenCode CLI.
pub const HARNESS_BIN_OPENCODE: &str = "opencode";

/// Display label for the built-in native harness.
pub const HARNESS_LABEL_NATIVE: &str = "Native Shell";

/// Display label for Claude Code harness.
pub const HARNESS_LABEL_CLAUDE: &str = "Claude Code";

/// Display label for Codex harness.
pub const HARNESS_LABEL_CODEX: &str = "Codex CLI";

/// Display label for Gemini CLI harness.
pub const HARNESS_LABEL_GEMINI: &str = "Gemini CLI";

/// Display label for Antigravity harness.
pub const HARNESS_LABEL_AGY: &str = "Antigravity (agy)";

/// Display label for OpenCode harness.
pub const HARNESS_LABEL_OPENCODE: &str = "OpenCode";

/// Audit summary text for operations denied by an explicit deny pattern.
pub const REASON_DENY_PATTERN: &str = "Blocked by explicit deny pattern";

/// Audit summary text for mutating operations blocked in Plan Read-Only mode.
pub const REASON_PLAN_READ_ONLY: &str = "Blocked while Plan (Read-Only) mode is active";

/// Audit summary text for operations requiring interactive user confirmation.
pub const REASON_APPROVAL_REQUIRED: &str = "Requires interactive approval or YOLO mode";

/// Audit summary text for operations auto-approved by YOLO mode.
pub const REASON_YOLO_ALLOWED: &str = "Auto-approved under YOLO mode";

/// Audit summary text for operations permitted by current policy.
pub const REASON_POLICY_ALLOWED: &str = "Allowed by active permission policy";
